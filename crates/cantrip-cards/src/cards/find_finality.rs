use cantrip_api::*;
use cantrip_mechanics::{choose, effects, select, targets};
use cantrip_oracle as oracle;

/// "You may put two +1/+1 counters on a creature you control." (CR 608.2d, 608.2c): the creature is chosen as the spell
/// resolves, and the choice may be none. It is not a target (CR 115.1), so a creature that has left by then is not chosen.
fn may_put_two_counters_on_a_creature_you_control(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let yours: Vec<ObjectId> = g.permanents_of(item.controller).into_iter().filter(|&p| g.chars(p).is(CardType::Creature)).collect();
    let chosen = choose::select(
        g,
        item.controller,
        item.object,
        Purpose::Choose,
        yours,
        select::creature_permanents(select::up_to(1)),
    )?;
    if let Some(&creature) = chosen.first() {
        g.add_counters(creature, CounterKind::PlusOne, 2);
    }
    Ok(())
}

/// "Then all creatures get -4/-4 until end of turn." (CR 611.2c, 608.2c, 704.5f): every creature on the battlefield as the spell
/// resolves, the controller's own included; the counters, if any, were put first, and a creature with toughness 0 or less dies.
fn finality(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    may_put_two_counters_on_a_creature_you_control(g, item)?;
    g.end_sentence();
    effects::pump_all_creatures(g, item.object, -4, -4);
    Ok(())
}

/// Find: "Return up to two target creature cards from your graveyard to your hand." (CR 115.1, 601.2c, 608.2b): each target still a
/// creature card in your graveyard returns together, and one that is gone is left out. Cast for {B/G}{B/G}, a hybrid symbol that
/// either black or green pays (CR 107.4e).
pub static FIND: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD.between(0, 2)], effects::return_each_target_to_hand),
    ..oracle::FIND
};

/// Finality: the counters of `may_put_two_counters_on_a_creature_you_control`, then the -4/-4 of `finality`, cast for {4}{B}{G}.
pub static FINALITY: CardDef = CardDef {
    spell: spell(&[], finality),
    ..oracle::FINALITY
};

pub static CARD: CardDef = CardDef { split: Some((&FIND, &FINALITY)), ..oracle::FIND_FINALITY };

pub static EXTRA: &[&CardDef] = &[&FIND, &FINALITY];
