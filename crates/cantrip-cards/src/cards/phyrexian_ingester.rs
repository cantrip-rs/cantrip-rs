use cantrip_api::*;
use cantrip_mechanics::{effects, statics, targets, triggers};
use cantrip_oracle as oracle;

/// "This creature gets +X/+Y, where X is the exiled creature card's power and Y is its toughness" (CR 613.4c, 607.2a): the card's
/// values in exile, a characteristic-defining ability's included, kept up to date (the 2011-06-01 rulings). A card that is no
/// creature card in exile gives nothing; with two exiled, both count (CR 607.3). An X or a Y
/// that comes out below zero is zero (CR 107.1b).
fn plus_the_exiled_cards_power_and_toughness(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let (mut x, mut y) = (0, 0);
    for card in view.exiled_with(view.linked_to(source)) {
        let theirs = view.chars(card);
        if theirs.is(CardType::Creature) {
            x += theirs.power.unwrap_or(0);
            y += theirs.toughness.unwrap_or(0);
        }
    }
    chars.power = chars.power.map(|v| v + x.max(0));
    chars.toughness = chars.toughness.map(|v| v + y.max(0));
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        effects::may_exile_first_target_with_this,
        "Imprint \u{2014} When this creature enters, you may exile target nontoken creature.",
    )
    .targets(&[targets::NONTOKEN_CREATURE])],
    statics: &[static_ability(
        Layer::PtModify,
        statics::itself,
        plus_the_exiled_cards_power_and_toughness,
        "This creature gets +X/+Y, where X is the exiled creature card's power and Y is its toughness.",
    )],
    ..oracle::PHYREXIAN_INGESTER
};
