#[derive(Clone)]
pub struct ResetPorts<U, P, H, S, R, L, C> {
    pub users: U,
    pub resets: P,
    pub hasher: H,
    pub sessions: S,
    pub limiter: R,
    pub lockout: L,
    pub clock: C,
}
