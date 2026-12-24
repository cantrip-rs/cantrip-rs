use cantrip_api::*;
use cantrip_mechanics::{choose, effects, pump, targets, triggers};
use cantrip_oracle as oracle;

/// "You may cast target instant or sorcery card from your graveyard by paying {R}{R} in addition to its other costs. If that spell
/// would be put into a graveyard, exile it instead. When you cast that spell, ..." (CR 118.8, 601.2f, 608.2g): cast as the ability
/// resolves, its own costs and {R}{R} paid. The reflexive ability (CR 603.12) triggers only if the card became a spell - a cast that
/// was given up is none (CR 734.1) - and is about that spell.
fn may_cast_target_for_rr_more(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    let terms = CastTerms { added: mana("{R}{R}"), exile_instead: ExileInstead::Spell, ..CastTerms::default() };
    if g.cast_ways_during_resolution_as(card, terms).is_empty() || !effects::ask_may(g, item.controller, card, Purpose::Cast)? {
        return Ok(());
    }
    let ways = g.cast_ways_during_resolution_as(card, terms);
    let way = choose::cast_way(g, item.controller, card, ways)?.map(|w| w.way);
    g.cast_during_resolution_as(card, CastTerms { way, ..terms })?;
    if let Some(spell) = g.obj(card).became {
        let this = g.card_id(&CARD);
        g.reflexive_trigger(item.object, item.controller, AbilityRef::delayed(this, 0), Target::Object(spell));
    }
    Ok(())
}

/// "This creature gets +X/+0 until end of turn, where X is that spell's mana value" (CR 202.3, 608.2h): read as the ability resolves,
/// or as the spell last existed on the stack.
fn this_gets_that_spells_mana_value(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Target::Object(spell) = item.subject {
        let x = g.mana_value(spell) as i32;
        pump(g, item.object, item.object, x, 0);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        may_cast_target_for_rr_more,
        "Whenever this creature attacks, you may cast target instant or sorcery card from your graveyard by paying {R}{R} in addition to its other costs. If that spell would be put into a graveyard, exile it instead. When you cast that spell, this creature gets +X/+0 until end of turn, where X is that spell's mana value.",
    )
    .targets(&[targets::INSTANT_OR_SORCERY_IN_YOUR_GRAVEYARD])],
    delayed: &[delayed_trigger(
        this_gets_that_spells_mana_value,
        "When you cast that spell, this creature gets +X/+0 until end of turn, where X is that spell's mana value.",
    )],
    ..oracle::OGRE_BATTLECASTER
};
