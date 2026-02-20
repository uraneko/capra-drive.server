use super::Error;
use pheasant::http::{
    ErrorStatus, err_stt,
    server::{Request, Respond},
};
use pheasant::services::{Resource, Socket};
use std::path::PathBuf;

pub struct File(PathBuf);

// uri: /file...
impl File {
    pub fn new(req: &Request) -> Result<Self, Error> {
        let Some(query) = req.query() else {
            return Err(Error::UriHasNoQuery);
        };

        let (Some(path), Some(file)) = (query.param("path"), query.param("file")) else {
            return Err(Error::ReadFileFailed);
        };

        Ok(Self(PathBuf::from([path, "/", file].concat())))
    }

    fn data(&self) -> Result<String, Error> {
        std::fs::read_to_string(&self.0).map_err(|_| Error::ReadFileFailed)
    }
}

impl Resource<Socket> for File {
    async fn get(
        self,
        socket: &mut Socket,
        req: Request,
        resp: &mut Respond,
    ) -> Result<(), ErrorStatus> {
        Ok(())
    }
}
