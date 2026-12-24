#[derive(Clone)]
pub struct DeliveryPorts<U, P, O, M, T, C> {
    pub users: U,
    pub resets: P,
    pub outbox: O,
    pub mailer: M,
    pub tokens: T,
    pub clock: C,
}
