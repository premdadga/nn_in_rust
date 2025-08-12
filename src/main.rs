use activation::SIGMOID;
use network::Network;

pub mod activation;
pub mod matrix;
pub mod network;
fn main() {
    let inputs = vec![
        vec![0.0, 0.0],
        vec![0.0, 1.0],
        vec![1.0, 0.0],
        vec![1.0, 1.0],
    ];
    let targets = vec![vec![0.0], vec![1.0], vec![1.0], vec![0.0]];

    let mut network = Network::new(vec![2, 3, 1], 0.5, SIGMOID);

    network.train(inputs, targets, 1000);

    println!("{:?}", network.fwd_prop(vec![0.0, 0.0]));
    println!("{:?}", network.fwd_prop(vec![0.0, 1.0]));
    println!("{:?}", network.fwd_prop(vec![1.0, 0.0]));
    println!("{:?}", network.fwd_prop(vec![1.0, 1.0]));
}
