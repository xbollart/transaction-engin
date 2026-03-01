#[derive(Default)]
pub struct Account {
    pub available: f64,
    pub held: f64,
    pub locked: bool,
}
