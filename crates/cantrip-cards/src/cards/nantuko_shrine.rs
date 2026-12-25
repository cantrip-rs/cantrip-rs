use cantrip_api::*;
use cantrip_mechanics::{graveyards, same_name, tokens};
use cantrip_oracle as oracle;

/// "Whenever a player casts a spell", about the spell ("that spell") and the player who cast it ("that player"), both fixed as it is
/// cast (CR 603.2): the caster stays the same whoever controls the spell later, or once it has left the stack.
fn a_player_casts_a_spell(_: &dyn Query, _: &Asker, event: &Event) -> Option<Fired> {
    let Event::SpellCast { spell, player, .. } = *event else { return None };
    Some(Fired { subject: Target::Object(spell), data: [u32::from(player.0), u32::MAX] })
}

/// "That player creates X 1/1 green Squirrel creature tokens, where X is the number of cards in all graveyards with the same name as
/// that spell" (CR 111.1, 201.2, 608.2h): the player who cast it, whatever has become of the spell since. X is counted as the ability
/// resolves, with the name the spell has, or last had on the stack; the spell's own card counts if it is in a graveyard by then,
/// countered in response. A card shares the name if any of its names is one of the spell's (CR 201.2a).
fn that_player_creates_squirrels_for_each_card_with_the_same_name(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(spell) = item.subject.object() else { return Ok(()) };
    let caster = PlayerId(item.data[0] as u8);
    let x = graveyards::cards_in_graveyards(g.state()).filter(|&card| same_name(g, card, spell)).count() as u32;
    tokens::create(g, caster, &tokens::SQUIRREL, x)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, a_player_casts_a_spell),
        that_player_creates_squirrels_for_each_card_with_the_same_name,
        "Whenever a player casts a spell, that player creates X 1/1 green Squirrel creature tokens, where X is the number of cards in all graveyards with the same name as that spell.",
    )],
    ..oracle::NANTUKO_SHRINE
};

pub static EXTRA: &[&CardDef] = &[&tokens::SQUIRREL];
