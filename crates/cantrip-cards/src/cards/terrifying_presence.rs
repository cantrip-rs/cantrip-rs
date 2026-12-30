use cantrip_api::*;
use cantrip_mechanics::{prevention, targets};
use cantrip_oracle as oracle;

/// "Prevent all combat damage that would be dealt by creatures other than target creature this turn" (CR 615.1, 611.2a): the effect is about
/// the target creature, and prevents the combat damage from every creature but it, asked as the damage is dealt.
fn combat_damage_by_creatures_other_than(q: &dyn Query, _: &Asker, excluded: ObjectId, d: &DamageEvent) -> bool {
    d.combat && d.source != excluded && prevention::damage_by_a_creature(q, d)
}

const COMBAT_DAMAGE_BY_OTHER_CREATURES: GrantedPreventionDef = GrantedPreventionDef {
    hint: "prevents all combat damage dealt by creatures other than that creature",
    damage: "combat damage",
    of_it: None,
    applies: combat_damage_by_creatures_other_than,
    portion: None,
    then: None,
    gain_prevented: false,
    text: "Prevent all combat damage that would be dealt by creatures other than target creature this turn.",
};

/// The target creature is the one the effect is about, so it is excluded from the damage prevented.
fn prevent_combat_damage_by_other_creatures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.add_effect(
        item.object,
        creature,
        EffectKind::Prevention { card: item.ability.card, index: 0, to: Target::None, shield: Shield::All },
        Duration::EndOfTurn,
    );
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], prevent_combat_damage_by_other_creatures),
    granted_preventions: &[COMBAT_DAMAGE_BY_OTHER_CREATURES],
    ..oracle::TERRIFYING_PRESENCE
};
