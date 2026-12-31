use cantrip_api::*;
use cantrip_mechanics::cost_reduction;
use cantrip_oracle as oracle;

/// "Haughty Djinn's power is equal to the number of instant and sorcery cards in your graveyard." (CR 604.3): characteristic-defining,
/// so it holds in every zone. Its toughness is printed as 4.
fn power_is_instants_and_sorceries_in_your_graveyard(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let you = q.controller(source);
    let n = q
        .state()
        .graveyard_cards(you)
        .filter(|&id| q.chars(id).is(CardType::Instant) || q.chars(id).is(CardType::Sorcery))
        .count();
    chars.power = Some(n as i32);
}

pub static CARD: CardDef = CardDef {
    statics: &[characteristic_defining(
        Layer::PtDefine,
        power_is_instants_and_sorceries_in_your_graveyard,
        "Haughty Djinn's power is equal to the number of instant and sorcery cards in your graveyard.",
    )
    .lost_pt(0, 4)],
    cost_changes: &[cost_reduction::instants_and_sorceries_you_cast_cost_less::<1>],
    ..oracle::HAUGHTY_DJINN
};
