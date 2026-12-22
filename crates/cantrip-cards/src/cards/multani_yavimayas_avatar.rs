use cantrip_api::*;
use cantrip_mechanics::statics::{card_type_cards_in_your_graveyard, itself};
use cantrip_mechanics::{effects, lands, targets};
use cantrip_oracle as oracle;

/// "Multani gets +1/+1 for each land you control and each land card in your graveyard" (CR 613.4c): the lands on the battlefield
/// and the land cards in the graveyard, counted together.
fn plus_one_per_land_you_control_and_land_card_in_your_graveyard(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let n = lands::count_you_control(q, source, &|c| c.is(CardType::Land)) + card_type_cards_in_your_graveyard(q, source, CardType::Land) as i32;
    chars.power = chars.power.map(|v| v + n);
    chars.toughness = chars.toughness.map(|v| v + n);
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        itself,
        plus_one_per_land_you_control_and_land_card_in_your_graveyard,
        "Multani gets +1/+1 for each land you control and each land card in your graveyard.",
    )],
    abilities: &[ability(
        cost("{1}{G}").and(Cost::return_to_hand(2, targets::filters::land)),
        effects::return_this_to_hand,
        "{1}{G}, Return two lands you control to their owner's hand: Return this card from your graveyard to your hand.",
    )
    .from(ZoneKind::Graveyard)],
    ..oracle::MULTANI_YAVIMAYAS_AVATAR
};
