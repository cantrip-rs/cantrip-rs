use cantrip_api::*;
use cantrip_mechanics::{effects, tokens, triggers};
use cantrip_oracle as oracle;

/// "Whenever another colorless creature you control enters" (CR 603.6a, 105.2c): a creature other than this one entering under
/// your control, with no color as it stands on the battlefield.
fn another_colorless_creature_you_control_enters(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    triggers::another_creature_you_control_enters(q, me, event)?;
    let Event::ZoneChange { new, .. } = event else { return None };
    if q.chars(*new).colors.is_empty() { Fired::PLAIN } else { None }
}

/// Both abilities work only on the battlefield (CR 113.6), so casting this creature does not trigger the first, nor does its
/// own entering the second. The first goes on the stack above the spell and resolves first, whatever becomes of that spell
/// (the 2024-06-07 ruling).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::SPELL_CAST, triggers::colorless_spell_you_cast),
            tokens::create_an_eldrazi_spawn,
            "Whenever you cast a colorless spell, create a 0/1 colorless Eldrazi Spawn creature token with \"Sacrifice this token: Add {C}.\"",
        ),
        triggered(
            when_asked(EventMask::ZONE_CHANGE, another_colorless_creature_you_control_enters),
            effects::damage_each_opponent_n::<1>,
            "Whenever another colorless creature you control enters, this creature deals 1 damage to each opponent.",
        ),
    ],
    ..oracle::GLARING_FLESHRAKER
};

pub static EXTRA: &[&CardDef] = &[&tokens::ELDRAZI_SPAWN];
