use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Whenever enchanted player casts a spell other than the first spell they cast each turn or copies a spell" (CR 603.2, 707.10):
/// a spell cast by the player this Aura enchants after another they cast this turn, before the Curse arrived too, or a copy of a
/// spell made by that player (`Event::Copied` is a spell's alone; an ability's copy is `Event::AbilityCopied`). That player is
/// the subject ("them").
fn enchanted_player_casts_again_or_copies(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    let enchanted = q.obj(source).attached_player?;
    match event {
        Event::SpellCast { spell, player, .. }
            if *player == enchanted && q.history().casts_by(enchanted).any(|c| c.spell != *spell) =>
        {
            Fired::about(Target::Player(enchanted))
        }
        Event::Copied { player, .. } if *player == enchanted => Fired::about(Target::Player(enchanted)),
        _ => None,
    }
}

const ENCHANTED_PLAYER_CASTS_AGAIN_OR_COPIES: Trigger = when(EventMask(EventMask::SPELL_CAST.0 | EventMask::COPIED.0), enchanted_player_casts_again_or_copies);

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        ENCHANTED_PLAYER_CASTS_AGAIN_OR_COPIES,
        |g, item| effects::damage_that_player(g, item, 2),
        "Whenever enchanted player casts a spell other than the first spell they cast each turn or copies a spell, this Aura deals 2 damage to them.",
    )],
    enchant: Some(targets::PLAYER),
    ..oracle::CURSE_OF_SHAKEN_FAITH
};
