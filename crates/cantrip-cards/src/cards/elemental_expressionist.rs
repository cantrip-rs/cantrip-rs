use cantrip_api::*;
use cantrip_mechanics::{targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "Until end of turn, it gains '[a replacement]' and '[a triggered ability]'" (CR 611.2a, 613.1f): two abilities of the creature's
/// own, so its controller controls the trigger and makes the token. Given twice, each trigger is one of its own (the ruling).
fn it_gains_both(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    instruction(g, |g| {
        for ability in [0, 1] {
            g.add_effect(item.object, creature, EffectKind::AddAbility(AbilityRef::delayed(item.ability.card, ability)), Duration::EndOfTurn);
        }
    });
    Ok(())
}

/// "When this creature is put into exile" (CR 603.6c, 603.10a): this permanent moving from the battlefield to exile, by whatever
/// effect, looked back on as it last existed on the battlefield.
fn this_is_put_into_exile(_: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { old, from, to, .. } if *old == source && from.is(ZoneKind::Battlefield) && to.is(ZoneKind::Exile) => Fired::PLAIN,
        _ => None,
    }
}

/// "Create a 4/4 blue and red Elemental creature token" (CR 111.2): for the controller of the ability, the creature's as it left.
fn make_an_elemental(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::ELEMENTAL_4_4_BLUE_RED, 1)?;
    Ok(())
}

pub static EXTRA: &[&CardDef] = &[&tokens::ELEMENTAL_4_4_BLUE_RED];

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::MAGECRAFT,
        it_gains_both,
        "Magecraft \u{2014} Whenever you cast or copy an instant or sorcery spell, choose target creature you control. Until end of turn, it gains \"If this creature would leave the battlefield, exile it instead of putting it anywhere else\" and \"When this creature is put into exile, create a 4/4 blue and red Elemental creature token.\"",
    )
    .targets(&[targets::CREATURE_YOU_CONTROL])],
    delayed: &[
        AbilityDef::ExileOnLeave(ExileOnLeaveDef { text: "If this creature would leave the battlefield, exile it instead of putting it anywhere else." }),
        triggered(
            when(EventMask::ZONE_CHANGE, this_is_put_into_exile),
            make_an_elemental,
            "When this creature is put into exile, create a 4/4 blue and red Elemental creature token.",
        ),
    ],
    ..oracle::ELEMENTAL_EXPRESSIONIST
};
