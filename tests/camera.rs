use roleparty_contract_screen_table::transport::{Identity, Server, connect};
use roleparty_contract_screen_table::{Camera, PROTOCOL};

#[tokio::test]
async fn the_table_receives_the_camera_sent_by_the_screen() {
    let identity = Identity::generate().unwrap();
    let server = Server::bind("127.0.0.1:0".parse().unwrap(), &identity, PROTOCOL).unwrap();
    let address = server.local_address().unwrap();
    let camera = Camera { x: 1500.0, y: 1236.0, zoom: 0.5 };

    let table = tokio::spawn(async move {
        let connection = server.accept().await.unwrap();
        connection.recv_latest::<Camera>().await.unwrap()
    });

    let screen = connect(address, PROTOCOL, identity.fingerprint()).await.unwrap();
    screen.send_latest(&camera).unwrap();
    assert_eq!(table.await.unwrap(), camera);
}
