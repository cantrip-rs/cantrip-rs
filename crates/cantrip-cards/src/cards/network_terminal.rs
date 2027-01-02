use cantrip_api::*;
use cantrip_mechanics::{effects, untapped_artifact_you_control};
use cantrip_oracle as oracle;

/// "Tap another untapped artifact you control" (CR 118.3): an untapped artifact you control, never the Terminal itself.
fn other_untapped_artifact_you_control(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    id != asker.source && untapped_artifact_you_control(q, asker, id)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add_any_color(1), "{T}: Add one mana of any color."),
        ability(
            cost("{1}").and(TAP).and(Cost::tap_untapped(1, other_untapped_artifact_you_control)),
            effects::draw_then_discard::<1, 1>,
            "{1}, {T}, Tap another untapped artifact you control: Draw a card, then discard a card.",
        ),
    ],
    ..oracle::NETWORK_TERMINAL
};
