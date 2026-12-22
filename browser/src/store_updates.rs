//! Microsoft Store package updates. All WinRT calls and polling stay on the native
//! window's UI thread; the app never installs a standalone executable in this edition.
use winit::window::Window;

pub enum InstallOutcome { Completed, Canceled, Deferred(String) }
pub enum Completion { Checked(Result<bool,String>), Installed(Result<InstallOutcome,String>) }

#[cfg(all(windows,feature="microsoft-store"))]
mod native {
    use super::*;
    use std::time::{Duration,Instant};
    use windows::{
        core::Interface,
        Services::Store::{StoreContext,StorePackageUpdate,StorePackageUpdateResult,StorePackageUpdateState,StorePackageUpdateStatus},
        Win32::{Foundation::HWND,System::WinRT::{RoInitialize,RoUninitialize,RO_INIT_SINGLETHREADED},UI::Shell::IInitializeWithWindow},
    };
    use windows_collections::IVectorView;
    use windows_future::{AsyncStatus,IAsyncOperation,IAsyncOperationWithProgress};
    use wry::raw_window_handle::{HasWindowHandle,RawWindowHandle};

    struct Apartment;
    impl Apartment {
        fn initialize()->windows::core::Result<Self>{
            unsafe { RoInitialize(RO_INIT_SINGLETHREADED)?; }
            Ok(Self)
        }
    }
    impl Drop for Apartment {fn drop(&mut self){unsafe{RoUninitialize();}}}
    type Packages=IVectorView<StorePackageUpdate>;
    type Check=IAsyncOperation<Packages>;
    type Install=IAsyncOperationWithProgress<StorePackageUpdateResult,StorePackageUpdateStatus>;
    enum Pending { Check(Check,Instant), Install(Install) }
    #[derive(Default)]
    pub struct StoreUpdater {
        // Release WinRT objects before balancing the UI-thread initialization.
        pending:Option<Pending>,
        packages:Option<Packages>,
        context:Option<StoreContext>,
        apartment:Option<Apartment>,
    }
    impl StoreUpdater {
        fn context(&mut self,window:&Window)->Result<&StoreContext,String>{
            if self.context.is_none(){
                if self.apartment.is_none(){
                    self.apartment=Some(Apartment::initialize().map_err(|e|e.to_string())?);
                }
                let handle=window.window_handle().map_err(|e|e.to_string())?;
                let RawWindowHandle::Win32(h)=handle.as_raw() else{return Err("No Windows owner window.".into())};
                let context=StoreContext::GetDefault().map_err(|e|e.to_string())?;
                let owner=context.cast::<IInitializeWithWindow>().map_err(|e|e.to_string())?;
                unsafe{owner.Initialize(HWND(h.hwnd.get() as *mut std::ffi::c_void)).map_err(|e|e.to_string())?;}
                self.context=Some(context);
            }
            self.context.as_ref().ok_or_else(||"Microsoft Store connection unavailable.".into())
        }
        pub fn available(&self)->bool{self.packages.is_some()}
        pub fn check(&mut self,window:&Window)->Result<(),String>{
            if self.pending.is_some(){return Err("An update operation is already running.".into())}
            self.packages=None;
            let operation=self.context(window)?.GetAppAndOptionalStorePackageUpdatesAsync().map_err(|e|e.to_string())?;
            self.pending=Some(Pending::Check(operation,Instant::now()));
            Ok(())
        }
        pub fn install(&mut self)->Result<(),String>{
            if self.pending.is_some(){return Err("An update operation is already running.".into())}
            let packages=self.packages.as_ref().ok_or("Check for an available update first.")?;
            let context=self.context.as_ref().ok_or("Microsoft Store connection unavailable.")?;
            // Store shows its own confirmation and may close the running app.
            let iterable=packages.cast::<windows_collections::IIterable<StorePackageUpdate>>().map_err(|e|e.to_string())?;
            let operation=context.RequestDownloadAndInstallStorePackageUpdatesAsync(&iterable).map_err(|e|e.to_string())?;
            self.pending=Some(Pending::Install(operation));
            Ok(())
        }
        pub fn poll(&mut self)->Option<Completion>{
            match self.pending.take()?{
                Pending::Check(op,started)=>{
                    match op.Status(){
                        Ok(s) if s==AsyncStatus::Started && started.elapsed()<Duration::from_secs(60)=>{
                            self.pending=Some(Pending::Check(op,started));None
                        }
                        Ok(s) if s==AsyncStatus::Started=>{
                            let _=op.Cancel();
                            Some(Completion::Checked(Err("The Store update check timed out. Try again.".into())))
                        }
                        Ok(s) if s==AsyncStatus::Completed=>{
                            let result=op.GetResults().and_then(|packages|{let available=packages.Size()?>0;if available{self.packages=Some(packages);}Ok(available)}).map_err(|e|e.to_string());
                            Some(Completion::Checked(result))
                        }
                        Ok(s) if s==AsyncStatus::Canceled=>Some(Completion::Checked(Err("The update check was canceled.".into()))),
                        Ok(_)=>Some(Completion::Checked(Err(op.GetResults().err().map(|e|e.to_string()).unwrap_or_else(||"Microsoft Store could not check for updates.".into())))),
                        Err(e)=>Some(Completion::Checked(Err(e.to_string()))),
                    }
                }
                Pending::Install(op)=>{
                    match op.Status(){
                        Ok(s) if s==AsyncStatus::Started=>{self.pending=Some(Pending::Install(op));None}
                        Ok(s) if s==AsyncStatus::Canceled=>Some(Completion::Installed(Ok(InstallOutcome::Canceled))),
                        Ok(s) if s==AsyncStatus::Completed=>{
                            let result=op.GetResults().and_then(|r|r.OverallState()).map(|state|{
                                if state==StorePackageUpdateState::Completed{self.packages=None;InstallOutcome::Completed}
                                else if state==StorePackageUpdateState::Canceled{InstallOutcome::Canceled}
                                else{InstallOutcome::Deferred(format!("{state:?}"))}
                            }).map_err(|e|e.to_string());
                            Some(Completion::Installed(result))
                        }
                        Ok(_)=>Some(Completion::Installed(Err(op.GetResults().err().map(|e|e.to_string()).unwrap_or_else(||"Microsoft Store could not install the update.".into())))),
                        Err(e)=>Some(Completion::Installed(Err(e.to_string()))),
                    }
                }
            }
        }
    }
}
#[cfg(all(windows,feature="microsoft-store"))]
pub use native::StoreUpdater;

#[cfg(not(all(windows,feature="microsoft-store")))]
#[derive(Default)]
pub struct StoreUpdater;
#[cfg(not(all(windows,feature="microsoft-store")))]
impl StoreUpdater {
    pub fn available(&self)->bool{false}
    pub fn check(&mut self,_:&Window)->Result<(),String>{Err("Microsoft Store updates are not available in this build.".into())}
    pub fn install(&mut self)->Result<(),String>{Err("Microsoft Store updates are not available in this build.".into())}
    pub fn poll(&mut self)->Option<Completion>{None}
}
