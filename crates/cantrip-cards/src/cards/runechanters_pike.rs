use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

/// "Gets +X/+0, where X is the number of instant and sorcery cards in your graveyard" (CR 613.4c, layer 7c): "your" is the
/// Equipment's controller, and X is counted each time the layers are.
fn plus_instant_and_sorcery_cards_in_your_graveyard_power(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let x = statics::instant_and_sorcery_cards_in_your_graveyard(q, source) as i32;
    chars.power = chars.power.map(|v| v + x);
}

pub static CARD: CardDef = CardDef {
    abilities: &[equip(mana("{2}"), "Equip {2}")],
    statics: &[
        static_ability(
            Layer::Ability,
            attached_object,
            statics::have_first_strike,
            "Equipped creature has first strike and gets +X/+0, where X is the number of instant and sorcery cards in your graveyard.",
        ),
        static_ability(
            Layer::PtModify,
            attached_object,
            plus_instant_and_sorcery_cards_in_your_graveyard_power,
            "Equipped creature has first strike and gets +X/+0, where X is the number of instant and sorcery cards in your graveyard.",
        )
        .continues(),
    ],
    ..oracle::RUNECHANTERS_PIKE
};
