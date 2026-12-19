pub trait NotaryContract<Runner>: Sized {
    fn notary_create(notary_runner: Runner) -> Self;
}
