use super::Error;
use pheasant::http::{
    ErrorStatus, err_stt,
    server::{Request, Respond},
};
use pheasant::services::{MessageBodyInfo, Resource, Socket};
use std::path::PathBuf;

#[derive(Debug)]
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

    fn read(&self) -> Result<Vec<u8>, Error> {
        std::fs::read(&self.0).map_err(|_| Error::ReadFileFailed)
    }
}

impl Resource<Socket> for File {
    async fn get(
        self,
        socket: &mut Socket,
        req: Request,
        resp: &mut Respond,
    ) -> Result<(), ErrorStatus> {
        let data = self.read()?;
        MessageBodyInfo::new(&data).dump_headers(resp.headers_mut());
        resp.body_mut().extend(data);

        Ok(())
    }
}
