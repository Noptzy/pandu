use pandu_presentation::AppState;
use pandu_testkit::FakeServices;

pub fn app_state(expose_docs: bool) -> AppState {
    FakeServices {
        expose_docs,
        ..FakeServices::default()
    }
    .state()
}
