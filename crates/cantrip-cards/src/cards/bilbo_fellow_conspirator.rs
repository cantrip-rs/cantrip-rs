use cantrip_api::*;
use cantrip_mechanics::replacements::{plus_that_many, subtype_tokens_under_your_control};
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// "If you would create a Food token" (CR 614.1a): tokens created under your control that would be Foods, a copy that is one as well
/// (CR 707.2). Food is an artifact type and no word a text-changing effect changes.
fn you_would_create_a_food(q: &dyn Query, me: &Asker, p: &Proposal) -> bool {
    subtype_tokens_under_your_control(q, me, p, Subtype::Food)
}

/// "Instead create a Food token and a Treasure token": with each Food a Treasure in the same event, so N Foods come with N
/// Treasures (the card's ruling). The Foods stay the tokens the instruction makes, whatever else it says of them.
fn and_a_treasure(q: &dyn Query, me: &Asker, t: &TokenCreation) -> Vec<Plus> {
    vec![plus_that_many(q, me, &tokens::TREASURE, t.count)]
}

pub static CARD: CardDef = CardDef {
    replacements: &[plus_tokens(you_would_create_a_food, and_a_treasure, "creates a Food token and a Treasure token each instead")],
    ..oracle::BILBO_FELLOW_CONSPIRATOR
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
