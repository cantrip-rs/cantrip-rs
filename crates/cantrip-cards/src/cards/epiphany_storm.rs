use cantrip_api::*;
use cantrip_mechanics::{attach::attached_object, effects, statics::grant_delayed_ability, targets};
use cantrip_oracle as oracle;

/// The granted ability is the enchanted creature's own (CR 113.6, 613.1f): "this creature" is that one, its {T} and discard are
/// paid by whoever controls it, and the card drawn is the controller's (CR 121.1), as the granted ability resolves.
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    delayed: &[ability(
        cost("{R}, {T}").and(discard_cards(1)),
        effects::draw_a_card,
        "{R}, {T}, Discard a card: Draw a card.",
    )],
    statics: &[static_ability(
        Layer::Ability,
        attached_object,
        grant_delayed_ability,
        "Enchanted creature has \"{R}, {T}, Discard a card: Draw a card.\"",
    )],
    ..oracle::EPIPHANY_STORM
};
