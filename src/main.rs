use pheasant::http::{ErrorStatus, Header, Protocol, err_stt, status};
use pheasant::services::{
    Server, Whitelist, http_error,
    print::server::{print_req, print_resp},
    request,
    socket::server::Socket,
};

mod services;
use services::lookup;

type Request = pheasant::http::Request<Vec<Header>>;
type Respond = pheasant::http::Respond<Vec<u8>>;

#[derive(Debug)]
enum Error {
    ServerMishap,
    ServerBroken,
    ServerUninit,
}

#[tokio::main]
async fn main() -> Result<(), Error> {
    let mut socket = Socket::builder("127.0.0.1:6608")
        .map_err(|_| Error::ServerUninit)?
        .database("data/main.db3")
        .build()
        .await
        .map_err(|_| Error::ServerUninit)?;

    println!("{}", socket.init_message());
    socket
        .event_loop(serve_files)
        .await
        .map_err(|_| Error::ServerMishap)?;

    Ok(())
}

async fn serve_files(server: &mut Socket) -> Result<(), ErrorStatus> {
    let whitelist = Whitelist::new()
        .addr("127.0.0.1:6680")
        .map_err(|_| err_stt!(500))?;
    let mut resp = Respond::new(Protocol::Http11, status!(200));
    let sock = server.inner();
    while let Ok(client) = sock.accept() {
        println!("client = >{:?}<", client);
        if !whitelist.guard(&client) {
            http_error(err_stt!(403), &mut resp);
            server
                .write(client.fd(), &mut resp)
                .map_err(|_| err_stt!(500))?;

            continue;
        }
        // parse req
        let n = server.read(client.fd()).map_err(|_| err_stt!(500))?;
        let req = &server.buf_ref()[..n];
        let Ok(req) = request(req) else {
            http_error(err_stt!(400), &mut resp);
            server
                .write(client.fd(), &mut resp)
                .map_err(|_| err_stt!(500))?;

            continue;
        };
        print_req(&req);

        // lookup should fetch whole service chains
        let service = match lookup(req.path()) {
            Err(err) => {
                http_error(err, &mut resp);
                server
                    .write(client.fd(), &mut resp)
                    .map_err(|_| err_stt!(500))?;

                continue;
            }
            Ok(service) => service,
        };

        if let Err(err) = server.service(req, &mut resp, service).await {
            http_error(err, &mut resp);
            server
                .write(client.fd(), &mut resp)
                .map_err(|_| err_stt!(500))?;

            continue;
        }
        print_resp(&resp);

        server
            .write(client.fd(), &mut resp)
            .map_err(|_| err_stt!(500))?;

        client.shutdown_readwrite().map_err(|_| err_stt!(500))?;
        client.close().map_err(|_| err_stt!(500))?;
    }

    Ok(())
}
