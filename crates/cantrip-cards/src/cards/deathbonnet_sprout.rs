use cantrip_api::*;
use cantrip_mechanics::{choose, creature_cards_in_graveyard, effects, graveyards, select, triggers};
use cantrip_oracle as oracle;

/// "Mill a card. Then if there are three or more creature cards in your graveyard, transform this creature." (CR 701.17a, 608.2c).
fn mill_then_transform(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::you_mill::<1>(g, item)?;
    if creature_cards_in_graveyard(g, item.controller) >= 3 {
        g.transform_by(item.object, item)?;
    }
    Ok(())
}

/// "You may exile a card from a graveyard. If a creature card was exiled this way, put a +1/+1 counter on this creature."
/// (CR 608.2d): any graveyard, chosen as the ability resolves; a creature card as it was in the graveyard.
fn may_exile_then_grow(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cards: Vec<ObjectId> = graveyards::cards_in_graveyards(g.state()).collect();
    let Some(&card) = choose::select(g, item.controller, item.object, Purpose::Exile, cards, select::cards(select::up_to(1)))?.first() else {
        return Ok(());
    };
    let creature = g.chars(card).is(CardType::Creature);
    let exiled = g.exile(card);
    if creature && g.obj(exiled).zone.is(ZoneKind::Exile) {
        effects::plus_one_counter_on_this(g, item)?;
    }
    Ok(())
}

pub static BACK: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        may_exile_then_grow,
        "At the beginning of your upkeep, you may exile a card from a graveyard. If a creature card was exiled this way, put a +1/+1 counter on this creature.",
    )],
    ..oracle::DEATHBONNET_HULK
};

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        mill_then_transform,
        "At the beginning of your upkeep, mill a card. Then if there are three or more creature cards in your graveyard, transform this creature.",
    )],
    back: Some(&BACK),
    ..oracle::DEATHBONNET_SPROUT
};
