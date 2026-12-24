#[derive(Clone)]
pub struct RecoveryPorts<U, P, O, H, S, R, L, C> {
    pub users: U,
    pub resets: P,
    pub outbox: O,
    pub hasher: H,
    pub sessions: S,
    pub limiter: R,
    pub lockout: L,
    pub clock: C,
}
