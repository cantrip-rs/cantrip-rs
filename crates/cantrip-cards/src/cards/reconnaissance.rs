use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Remove target attacking creature you control from combat and untap it." (CR 506.4, 701.26b): it stops being an
/// attacking, blocked or unblocked creature, so it deals and is dealt no combat damage from then on - activated after
/// combat damage, during the end of combat step, it has already dealt its damage and only untaps. What triggered on its
/// attack or its block is not undone (the 2004-10-04 ruling).
fn remove_from_combat_and_untap(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.remove_from_combat(creature);
    g.untap(creature);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            Cost::mana(ManaCost::ZERO),
            remove_from_combat_and_untap,
            "{0}: Remove target attacking creature you control from combat and untap it.",
        )
        .targets(&[targets::ATTACKING_CREATURE_YOU_CONTROL]),
    ],
    ..oracle::RECONNAISSANCE
};
