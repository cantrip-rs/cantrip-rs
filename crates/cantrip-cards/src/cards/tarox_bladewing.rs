use cantrip_api::*;
use cantrip_mechanics::{effects, library};
use cantrip_oracle as oracle;

const NAME: &str = "Tarox Bladewing";

/// "Discard another card named Tarox Bladewing" (CR 701.9a): a card of the activator's hand with that name (CR 201.2a). This
/// permanent is on the battlefield, so any card of the hand is another.
fn card_named_tarox(q: &dyn Query, _: &Asker, card: ObjectId) -> bool {
    library::object_names(q, card).contains(&NAME)
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        discard(1, card_named_tarox),
        effects::this_gets_plus_x_x_for_this_power,
        "Grandeur \u{2014} Discard another card named Tarox Bladewing: Tarox Bladewing gets +X/+X until end of turn, where X is its power.",
    )],
    ..oracle::TAROX_BLADEWING
};
