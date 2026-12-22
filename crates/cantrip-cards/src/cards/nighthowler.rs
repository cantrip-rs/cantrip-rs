use cantrip_api::*;
use cantrip_mechanics::{bestow, graveyards};
use cantrip_oracle as oracle;

/// "This creature and enchanted creature each get +X/+X, where X is the number of creature cards in all graveyards." (CR 613.4c,
/// 404.1): every player's graveyard counts, and X is counted anew whenever the bonus is applied.
fn plus_creature_cards_in_all_graveyards(q: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    let x = graveyards::creature_cards_in_graveyards_in_layers(q).count() as i32;
    chars.power = chars.power.map(|v| v + x);
    chars.toughness = chars.toughness.map(|v| v + x);
}

/// Bestow {2}{B}{B} (CR 702.103): the Aura form, whose "this creature" is the Aura and has no power or toughness to change.
pub static BESTOWED: CardDef = bestow::bestowed(oracle::NIGHTHOWLER);

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        bestow::itself_or_enchanted_creature,
        plus_creature_cards_in_all_graveyards,
        "This creature and enchanted creature each get +X/+X, where X is the number of creature cards in all graveyards.",
    )],
    bestow: Some(&BESTOWED),
    bestow_cost: mana("{2}{B}{B}"),
    ..oracle::NIGHTHOWLER
};

pub static EXTRA: &[&CardDef] = &[&BESTOWED];
