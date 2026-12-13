//! Build the catalog of families these integration tests use.

use rsemu_core::machine::Catalog;

pub(crate) fn catalog() -> Catalog {
    let mut c = Catalog::new();
    rsemu_cpu_z80::register(&mut c).expect("the test families compose");
    rsemu_dev_sms::register(&mut c).expect("the test families compose");
    c
}
