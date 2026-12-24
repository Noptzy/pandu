#[derive(Clone)]
pub struct AuthPorts<U, H, S, R, L, T, C> {
    pub users: U,
    pub hasher: H,
    pub sessions: S,
    pub limiter: R,
    pub lockout: L,
    pub tokens: T,
    pub clock: C,
}
