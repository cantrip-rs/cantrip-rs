use cantrip_api::*;
use cantrip_mechanics::statics::itself;
use cantrip_oracle as oracle;

/// "This creature gets +1/+1 for each creature card in your opponents' graveyards." (CR 613.4c): the opponents of this
/// permanent's controller. Only the graveyards count, not the creatures on the battlefield.
fn plus_one_for_each_creature_card_in_opponents_graveyards(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let you = q.controller(source);
    let state = q.state();
    let n: i32 = state
        .opponents(you)
        .map(|p| state.graveyard_cards(p).filter(|&id| q.chars(id).is(CardType::Creature)).count() as i32)
        .sum();
    chars.power = chars.power.map(|v| v + n);
    chars.toughness = chars.toughness.map(|v| v + n);
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        itself,
        plus_one_for_each_creature_card_in_opponents_graveyards,
        "This creature gets +1/+1 for each creature card in your opponents' graveyards.",
    )],
    ..oracle::WIGHT_OF_PRECINCT_SIX
};
