use cantrip_api::*;
use cantrip_mechanics::library;
use cantrip_oracle as oracle;

pub static CARD: CardDef =
    CardDef { spell: spell(&[], library::search_for_up_to_two_basic_lands_and_gates_tapped), ..oracle::CIRCUITOUS_ROUTE };
