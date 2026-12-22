//! Secret Arcade // Dusty Parlor, a Room (CR 709.5): each door is only what its text does; the Room has the abilities of its
//! unlocked doors (`layers::doors`, `CardTable::texts`).

use cantrip_api::*;
use cantrip_mechanics::{statics, targets, triggers::ENCHANTMENT_SPELL_YOU_CAST};
use cantrip_oracle as oracle;

/// "Nonland permanents you control and permanent spells you control are enchantments in addition to their other types" (CR
/// 205.1b, 613.1d, layer 4): the nonland permanents its controller controls on the battlefield, and the spells its controller
/// controls on the stack that are permanent spells - every spell but an instant or a sorcery (CR 112.1). An ability on the
/// stack has no card types, so it is not a spell at all.
fn nonland_permanents_and_permanent_spells_you_control(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    if q.controller(affected) != q.controller(source) {
        return false;
    }
    match q.state().obj(affected).zone.kind() {
        ZoneKind::Battlefield => !so_far.is(CardType::Land),
        ZoneKind::Stack => so_far.types != TypeSet::NONE && !so_far.is(CardType::Instant) && !so_far.is(CardType::Sorcery),
        _ => false,
    }
}

/// Dusty Parlor: "Whenever you cast an enchantment spell, put a number of +1/+1 counters equal to that spell's mana value on up
/// to one target creature." The spell's mana value as the ability resolves, or as it last was on the stack if it has left
/// (CR 608.2h); no counters if the creature is no longer a legal target or none was chosen.
fn counters_equal_to_that_spells_mana_value(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(spell) = item.subject else { return Ok(()) };
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let amount = g.mana_value(spell) as i32;
    g.add_counters(creature, CounterKind::PlusOne, amount);
    Ok(())
}

/// Secret Arcade: its static ability, while this door is unlocked.
pub static SECRET_ARCADE: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Type,
        nonland_permanents_and_permanent_spells_you_control,
        statics::enchantment_too,
        "Nonland permanents you control and permanent spells you control are enchantments in addition to their other types.",
    )
    .everywhere()],
    ..oracle::SECRET_ARCADE
};

/// Dusty Parlor: its triggered ability, while this door is unlocked.
pub static DUSTY_PARLOR: CardDef = CardDef {
    abilities: &[triggered(
        ENCHANTMENT_SPELL_YOU_CAST,
        counters_equal_to_that_spells_mana_value,
        "Whenever you cast an enchantment spell, put a number of +1/+1 counters equal to that spell's mana value on up to one target creature.",
    )
    .targets(&[up_to_one(targets::creature_filter)])],
    ..oracle::DUSTY_PARLOR
};

pub static CARD: CardDef = CardDef { split: Some((&SECRET_ARCADE, &DUSTY_PARLOR)), ..oracle::SECRET_ARCADE_DUSTY_PARLOR };

pub static EXTRA: &[&CardDef] = &[&SECRET_ARCADE, &DUSTY_PARLOR];
