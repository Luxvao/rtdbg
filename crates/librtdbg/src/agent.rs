use std::sync::{Arc, Mutex};

use serde_json::Value;

use crate::{
    api::Request,
    comms::send_request,
    error::Error,
    os::{NativeRuntimeProvider, runtime::RuntimeProvider},
    script::ScriptId,
};

pub use rtdbg_proc_macro::rpc;

pub static DEFAULT_AGENT: Mutex<Option<Agent>> = Mutex::new(None);

pub struct Script {
    pub script_id: ScriptId,
    pub agent: Agent,
}

#[derive(Clone)]
pub struct Agent {
    pid: u32,
    stream: Arc<Mutex<crate::os::ipc::UnixStream>>,
}

impl Agent {
    pub fn set_default(&self) -> Result<(), Error> {
        *DEFAULT_AGENT.lock()? = Some(self.clone());

        Ok(())
    }

    pub fn connect(pid: u32) -> Result<Agent, Error> {
        Ok(Agent {
            pid,
            stream: Arc::new(Mutex::new(NativeRuntimeProvider::connect_socket(pid)?)),
        })
    }

    pub fn load_script<T: Into<String>>(&self, script: T) -> Result<Script, Error> {
        let req = Request::LoadScript {
            script: script.into(),
        };

        match send_request(&*self.stream.lock()?, &req)? {
            crate::api::Response::LoadSuccess { script_id } => Ok(Script {
                script_id,
                agent: self.clone(),
            }),
            resp => Err(Error::UnexpectedResponse(resp)),
        }
    }

    pub fn unload_script(&self, script: Script) -> Result<(), Error> {
        let req = Request::UnloadScript {
            script_id: script.script_id,
        };

        match send_request(&*self.stream.lock()?, &req)? {
            crate::api::Response::Success => Ok(()),
            resp => Err(Error::UnexpectedResponse(resp)),
        }
    }

    pub fn status(&self) -> Result<Vec<(ScriptId, String)>, Error> {
        let req = Request::Status;

        match send_request(&*self.stream.lock()?, &req)? {
            crate::api::Response::Status { loaded_scripts } => Ok(loaded_scripts),
            resp => Err(Error::UnexpectedResponse(resp)),
        }
    }

    pub fn rpcs(&self) -> Result<Vec<(ScriptId, Vec<(String, Vec<String>)>)>, Error> {
        let req = Request::AllRpcs;

        match send_request(&*self.stream.lock()?, &req)? {
            crate::api::Response::AllRpcs { rpcs } => Ok(rpcs),
            resp => Err(Error::UnexpectedResponse(resp)),
        }
    }

    pub fn call_rpc(
        &self,
        script_id: ScriptId,
        name: String,
        args: Vec<Value>,
    ) -> Result<Value, Error> {
        let req = Request::RunFunction {
            script_id,
            function: name,
            arguments: args,
        };

        match send_request(&*self.stream.lock()?, &req)? {
            crate::api::Response::RunSuccess { response } => Ok(response),
            resp => Err(Error::UnexpectedResponse(resp)),
        }
    }
}
