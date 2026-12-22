use cantrip_api::*;
use cantrip_mechanics::combat::EXCEPT_BY_HASTE;
use cantrip_mechanics::{escape, haste_until_end_of_turn, targets};
use cantrip_oracle as oracle;

/// "One or two target creatures each gain haste until end of turn. They can't be blocked this turn except by creatures with
/// haste." (CR 611.2a, 702.10, 509.1b): each creature still a legal target as this resolves gets both, from the spell's source;
/// a target that has become illegal is left alone (CR 608.2b) and the other still does its part. The restriction is the
/// resolved effect `EXCEPT_BY_HASTE` names (CR 113.1a, 611.2c), so it lasts the turn whatever the creature loses later.
fn creatures_gain_haste_and_cant_be_blocked_except_by_haste(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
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
    spell: Some(SpellDef { targets: &[targets::CREATURE.between(1, 2)], effect: creatures_gain_haste_and_cant_be_blocked_except_by_haste }),
    lasting_block_rules: &[EXCEPT_BY_HASTE],
    ways: &[escape::way(mana("{2}{U}{R}"), 4, "Escape—{2}{U}{R}, Exile four other cards from your graveyard")],
    ..oracle::RUN_FOR_YOUR_LIFE
};
