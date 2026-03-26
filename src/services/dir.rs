use super::Error;
use pheasant::prologue::{
    ErrorStatus, err_stt,
    server::{Request, Respond},
};
use pheasant::services::{Content, Resource, socket::server::Socket};
use std::fs::DirEntry;

fn file_name(entry: DirEntry) -> Result<String, Error> {
    entry
        .file_name()
        .into_string()
        .map_err(|_| Error::InvalidFileName)
}

#[derive(Debug, Default)]
pub struct Dir<'a> {
    path: &'a str,
    root: &'a str,
}

// uri: /dir...
impl<'a> Dir<'a> {
    pub fn new(req: &'a Request) -> Result<Self, Error> {
        let Some(query) = req.query() else {
            return Err(Error::UriHasNoQuery);
        };

        let (Some(root), Some(path)) = (query.param("root"), query.param("path")) else {
            return Err(Error::MissingQueryParams);
        };

        Ok(Self { root, path })
    }

    fn list(&self) -> Result<impl IntoIterator<Item = Result<DirEntry, Error>>, Error> {
        std::fs::read_dir([self.root, "/", self.path].concat())
            .map(|dir| {
                dir.map(|e| {
                    let Ok(e) = e else {
                        return Err(Error::CorruptFileEntry);
                    };

                    Ok(e)
                })
            })
            .map_err(|_| Error::ReadDirFailed)
    }
}

#[derive(Debug, serde::Serialize)]
pub struct Children {
    children: Vec<String>,
}

impl Children {
    fn from_entries(
        entries: impl IntoIterator<Item = Result<DirEntry, Error>>,
    ) -> Result<Self, Error> {
        Ok(Self {
            children: entries
                .into_iter()
                .inspect(|n| {
                    if n.is_err() {
                        println!("{:?}", n)
                    }
                })
                .flatten()
                .map(|n| file_name(n))
                .inspect(|n| {
                    if n.is_err() {
                        println!("{:?}", n)
                    }
                })
                .flatten()
                .collect(),
        })
    }
}

impl<'a> Resource<Socket> for Dir<'a> {
    async fn get(
        self,
        socket: &mut Socket,
        req: Request,
        resp: &mut Respond,
    ) -> Result<(), ErrorStatus> {
        let entries = self.list()?;
        let children = Children::from_entries(entries)?;
        let data = serde_json::to_vec(&children).map_err(|_| err_stt!(500))?;

        Content::new(&data).dump_headers(resp.headers_mut());
        resp.body_mut().extend(&data);

        Ok(())
    }
}
