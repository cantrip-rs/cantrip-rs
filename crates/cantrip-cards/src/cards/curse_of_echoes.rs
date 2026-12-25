use cantrip_api::*;
use cantrip_mechanics::{copy, targets};
use cantrip_oracle as oracle;

/// "Whenever enchanted player casts an instant or sorcery spell" (CR 603.2, 601.2i): the ability is about the spell, and `data[0]` is
/// the enchanted player, whom "each other player" leaves out.
const ENCHANTED_PLAYER_CASTS_INSTANT_OR_SORCERY: Trigger = when(EventMask::SPELL_CAST, |q, source, event| match event {
    Event::SpellCast { spell, player, .. }
        if q.obj(source).attached_player == Some(*player) && (q.chars(*spell).is(CardType::Instant) || q.chars(*spell).is(CardType::Sorcery)) =>
    {
        Some(Fired { subject: Target::Object(*spell), data: [u32::from(player.0), 0] })
    }
    _ => None,
});

/// "Each other player may copy that spell and may choose new targets for the copy they control" (CR 707.10c): the Curse's controller
/// too, unless they enchanted themselves.
fn each_other_player_may_copy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(spell) = item.subject.object() else { return Ok(()) };
    let enchanted = PlayerId(item.data[0] as u8);
    copy::each_may_copy_the_spell(g, item.object, spell, |_, p| p != enchanted).map(drop)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        ENCHANTED_PLAYER_CASTS_INSTANT_OR_SORCERY,
        each_other_player_may_copy,
        "Whenever enchanted player casts an instant or sorcery spell, each other player may copy that spell and may choose new targets for the copy they control.",
    )],
    enchant: Some(targets::PLAYER),
    ..oracle::CURSE_OF_ECHOES
};
