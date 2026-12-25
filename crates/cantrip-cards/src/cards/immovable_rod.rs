use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "For as long as this artifact remains tapped, another target permanent loses all abilities and can't attack or block" (CR
/// 611.2b, 508.1c, 509.1b): one instruction. The restrictions are effects on the permanent, not abilities it has.
fn loses_all_abilities_and_cant_attack_or_block(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = targets::object(g, item, 0) else { return Ok(()) };
    instruction(g, |g| {
        for kind in [EffectKind::LoseAllAbilities, EffectKind::CantAttack, EffectKind::CantBlock] {
            g.add_effect(item.object, permanent, kind, Duration::WhileSourceTapped);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_BECOMES_UNTAPPED, effects::venture_into_the_dungeon, "Whenever this artifact becomes untapped, venture into the dungeon."),
        ability(
            cost("{3}{W}").and(TAP),
            loses_all_abilities_and_cant_attack_or_block,
            "{3}{W}, {T}: For as long as this artifact remains tapped, another target permanent loses all abilities and can't attack or block.",
        )
        .targets(&[targets::OTHER_PERMANENT]),
    ],
    may_not_untap: true,
    ..oracle::IMMOVABLE_ROD
};
