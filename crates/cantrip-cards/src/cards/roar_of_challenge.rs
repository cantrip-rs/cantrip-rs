use cantrip_api::*;
use cantrip_mechanics::{combat, effects, ferocious, targets};
use cantrip_oracle as oracle;

/// "All creatures able to block target creature this turn do so." (CR 509.1c, 611.2c), then "Ferocious — That creature gains
/// indestructible until end of turn if you control a creature with power 4 or greater." (CR 207.2c, 702.12b): asked once, as
/// this resolves (the rulings), of any creature the caster controls, the target or not.
fn roar(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    combat::all_creatures_able_to_block_target_do_so(g, item)?;
    g.end_sentence();
    if ferocious::you_control(g, item.controller) {
        effects::target_creature_gains_indestructible(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], roar),
    lasting_rules: &[combat::ALL_CREATURES_ABLE_TO_BLOCK_IT_DO_SO],
    ..oracle::ROAR_OF_CHALLENGE
};
