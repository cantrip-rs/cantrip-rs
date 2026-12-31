use cantrip_api::*;
use cantrip_mechanics::{graveyards, regenerate};
use cantrip_oracle as oracle;

/// "Mortivore's power and toughness are each equal to the number of creature cards in all graveyards." (CR 604.3): counted with
/// the characteristics of the preceding layers, as Lhurgoyf's is.
fn power_and_toughness_are_the_creature_cards_in_all_graveyards(q: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    let count = graveyards::creature_cards_in_graveyards_in_layers(q).count() as i32;
    chars.power = Some(count);
    chars.toughness = Some(count);
}

pub static CARD: CardDef = CardDef {
    statics: &[characteristic_defining(
        Layer::PtDefine,
        power_and_toughness_are_the_creature_cards_in_all_graveyards,
        "Mortivore's power and toughness are each equal to the number of creature cards in all graveyards.",
    )
    .lost_pt(0, 0)],
    abilities: &[ability(cost("{B}"), regenerate::this_effect, "{B}: Regenerate this creature.")],
    ..oracle::MORTIVORE
};
