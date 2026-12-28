use cantrip_api::*;
use cantrip_mechanics::{creature_cards_in_graveyard, effects};
use cantrip_oracle as oracle;

/// "This creature gains indestructible until end of turn. Tap it. Then if there are four or more creature cards in your
/// graveyard, transform this creature." (CR 608.2c): counted after the rest, the card discarded for the cost among them.
fn indestructible_tap_then_transform(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::this_gains_indestructible_then_tap(g, item)?;
    if creature_cards_in_graveyard(g, item.controller) >= 4 {
        g.transform_by(item.object, item)?;
    }
    Ok(())
}

/// "Bloodsworn Knight's power and toughness are each equal to the number of creature cards in your graveyard." (CR 604.3).
fn creature_cards_in_your_graveyard(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let state = q.state();
    let count = state.graveyard_cards(state.obj(source).controller).filter(|&card| q.chars(card).is(CardType::Creature)).count() as i32;
    chars.power = Some(count);
    chars.toughness = Some(count);
}

pub static BACK: CardDef = CardDef {
    statics: &[characteristic_defining(
        Layer::PtDefine,
        creature_cards_in_your_graveyard,
        "Bloodsworn Knight's power and toughness are each equal to the number of creature cards in your graveyard.",
    )
    .lost_pt(0, 0)],
    abilities: &[ability(
        cost("{1}{B}").and(discard_cards(1)),
        effects::this_gains_indestructible_then_tap,
        "{1}{B}, Discard a card: This creature gains indestructible until end of turn. Tap it.",
    )],
    ..oracle::BLOODSWORN_KNIGHT
};

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}{B}").and(discard_cards(1)),
        indestructible_tap_then_transform,
        "{1}{B}, Discard a card: This creature gains indestructible until end of turn. Tap it. Then if there are four or more creature cards in your graveyard, transform this creature.",
    )],
    back: Some(&BACK),
    ..oracle::BLOODSWORN_SQUIRE
};
