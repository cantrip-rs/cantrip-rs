use cantrip_api::*;
use cantrip_mechanics::{damage_each_target, replacements, targets};
use cantrip_oracle as oracle;

pub static INSULT: CardDef = CardDef {
    spell: spell(&[], replacements::damage_cant_be_prevented_and_is_replaced_this_turn),
    granted_replacements: &[granted_replacement(
        ReplacementKind::Damage,
        replacements::damage_from_a_source_you_control,
        replacements::it_deals_double_that_damage,
        "deals double that damage instead",
    )
    .text("If a source you control would deal damage this turn, it deals double that damage instead.")],
    ..oracle::INSULT
};

/// "Injury deals 2 damage to target creature and 2 damage to target player or planeswalker." (CR 120.3, 608.2b): one damage event for
/// both targets still legal.
fn injury(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    damage_each_target(g, item, 2);
    Ok(())
}

pub static INJURY: CardDef = CardDef { spell: spell(&[targets::CREATURE, targets::PLAYER_OR_PLANESWALKER], injury), ..oracle::INJURY };

pub static CARD: CardDef = CardDef { split: Some((&INSULT, &INJURY)), ..oracle::INSULT_INJURY };
pub static EXTRA: &[&CardDef] = &[&INSULT, &INJURY];
