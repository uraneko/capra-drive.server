use pheasant::prologue::{
    ErrorStatus, err_stt,
    server::{Request, Respond},
};
use pheasant::services::{Resource, Service, socket::server::Socket};

mod dir;
mod file;
mod routing;

use dir::Dir;
use file::File;
use routing::Routing;

#[derive(Debug)]
pub enum Error {
    UriHasNoQuery,
    ReadDirFailed,
    InvalidFileName,
    ReadFileFailed,
    CorruptFileEntry,
    MissingQueryParams,
}

impl From<Error> for ErrorStatus {
    fn from(e: Error) -> Self {
        use Error::*;

        match e {
            UriHasNoQuery => err_stt!(400),
            MissingQueryParams => err_stt!(400),
            ReadDirFailed => err_stt!(500),
            InvalidFileName => err_stt!(400),
            ReadFileFailed => err_stt!(500),
            CorruptFileEntry => err_stt!(500),
        }
    }
}

impl Service<Socket> for Services {
    async fn serve(
        &self,
        socket: &mut Socket,
        req: Request,
        resp: &mut Respond,
    ) -> Result<(), ErrorStatus> {
        match self {
            Self::Dir => Dir::new(&req.clone())?.run(socket, req, resp).await,
            Self::File => File::new(&req)?.run(socket, req, resp).await,
            Self::Routing => Routing::new(&req.path_str())?.run(socket, req, resp).await,
        }
    }
}

#[derive(Debug)]
pub enum Services {
    // main pages routing
    Routing,
    // meta operations such as fetching all the names of the children files of a dir, or renaming a file
    Dir,
    // contents operations such as reading a file or appending to it
    File,
}

pub const APP_ROUTES: &[&str] = &["/", "/index.html", "/home"];

pub fn lookup(path: &[String]) -> Result<Services, ErrorStatus> {
    if path.is_empty() {
        // not handling root '/' route yet
        return err_stt!(?404);
    }

    Ok(match path[0].as_str() {
        "file" => Services::File,
        "dir" => Services::Dir,
        p if APP_ROUTES.contains(&p) || p.starts_with("/assets/") => Services::Routing,
        _ => return err_stt!(?404),
    })
}
