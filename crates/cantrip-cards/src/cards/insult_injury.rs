use cantrip_api::*;
use cantrip_mechanics::{damage_each_target, replacements, targets};
use cantrip_oracle as oracle;

/// "If a source you control would deal damage this turn, it deals double that damage instead." (CR 614.1, 120.3): the damage's
/// source is one its controller controls as it is dealt, whatever it is and whether or not it is combat damage.
fn source_you_control(q: &dyn Query, asker: &Asker, _: ObjectId, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::Damage(d) if q.controller(d.source) == asker.controller)
}

fn double(q: &dyn Query, asker: &Asker, _: ObjectId, proposal: &mut Proposal) {
    replacements::double_that_damage(q, asker, proposal);
}

/// "Damage can't be prevented this turn. If a source you control would deal damage this turn, it deals double that damage
/// instead." (CR 615.12, 614.1): no damage can be prevented this turn, and the doubling is a replacement made for this turn
/// by the spell, in that order (CR 608.2c); it lasts until the turn ends (CR 611.2a).
fn insult(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.damage_cant_be_prevented();
    g.end_sentence();
    g.add_player_effect(
        item.controller,
        item.object,
        EffectKind::ReplacementRule { card: item.ability.card, index: 0, value: 0, player: None },
        Duration::EndOfTurn,
    );
    Ok(())
}

pub static INSULT: CardDef = CardDef {
    spell: spell(&[], insult),
    granted_replacements: &[granted_replacement(ReplacementKind::Damage, source_you_control, double, "deals double that damage instead")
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
