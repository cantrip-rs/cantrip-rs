use cantrip_api::*;
use cantrip_mechanics::combat::EXCEPT_BY_HASTE;
use cantrip_mechanics::{haste_until_end_of_turn, permanents_with_subtype_you_control, targets};
use cantrip_oracle as oracle;

/// "Up to X target creatures you control each gain haste until end of turn and can't be blocked this turn except by creatures
/// with haste" (CR 611.2a, 702.10, 509.1b, 608.2b): each target still legal gets both, as blockers are declared (CR 611.2c).
fn haste_and_evasion(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures = targets::legal_objects(g, item);
    g.one_instruction(&mut |g| {
        for &creature in &creatures {
            haste_until_end_of_turn(g, item.object, creature);
            g.add_effect(item.object, creature, EffectKind::BlockRestriction { card: item.ability.card, index: 0 }, Duration::EndOfTurn);
        }
        Ok(())
    })
}

pub static CARD: CardDef = CardDef {
    lasting_block_rules: &[EXCEPT_BY_HASTE],
    abilities: &[
        mana_ability(TAP, add_any_color(1), "{T}: Add one mana of any color."),
        ability(
            cost("{3}, {T}"),
            haste_and_evasion,
            "{3}, {T}: Up to X target creatures you control each gain haste until end of turn and can't be blocked this turn except by creatures with haste, where X is the number of Bobbleheads you control as you activate this ability.",
        )
        .targets(&[targets::CREATURE_YOU_CONTROL.between(0, TargetSpec::COUNTED)])
        .counted_by(|q, asker| permanents_with_subtype_you_control(q, asker.controller, q.words(asker.source).subtype(Subtype::Bobblehead)) as u32),
    ],
    ..oracle::AGILITY_BOBBLEHEAD
};
