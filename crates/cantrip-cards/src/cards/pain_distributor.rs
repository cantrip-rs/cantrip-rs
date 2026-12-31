use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// "Whenever a player casts their first spell each turn" (CR 603.2, 601.2i): any player's, counted from the turn's start
/// (`Event::SpellCast::nth`), so spells cast before Pain Distributor arrived count too. The caster is the ability's subject.
fn a_player_casts_their_first_spell(_: &dyn Query, _: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { player, nth: 1, .. } => Fired::about(Target::Player(*player)),
        _ => None,
    }
}

/// "... they create a Treasure token" (CR 111.10a): the caster, the player the ability is about (CR 608.2h), gets the Treasure,
/// not Pain Distributor's controller.
fn caster_creates_a_treasure(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(caster) = item.subject.player() else { return Ok(()) };
    tokens::create_treasure(g, caster)
}

/// "This creature deals 1 damage to that player" (CR 120.3a): the source is Pain Distributor itself, and the damage goes to the
/// player the ability is about, the artifact's controller.
fn one_damage_to_that_player(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = item.subject.player() else { return Ok(()) };
    g.damage(item.object, Target::Player(player), 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::SPELL_CAST, a_player_casts_their_first_spell),
            caster_creates_a_treasure,
            "Whenever a player casts their first spell each turn, they create a Treasure token.",
        ),
        triggered(
            triggers::AN_ARTIFACT_AN_OPPONENT_CONTROLS_IS_PUT_INTO_A_GRAVEYARD,
            one_damage_to_that_player,
            "Whenever an artifact an opponent controls is put into a graveyard from the battlefield, this creature deals 1 damage to that player.",
        ),
    ],
    ..oracle::PAIN_DISTRIBUTOR
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
