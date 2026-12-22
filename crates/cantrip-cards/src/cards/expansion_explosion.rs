use cantrip_api::*;
use cantrip_mechanics::{copy, damage_target, effects, targets};
use cantrip_oracle as oracle;

/// "Target instant or sorcery spell with mana value 4 or less" (CR 115.1, 202.3): an instant or sorcery spell on the stack whose
/// mana value is 4 or less, as it is cast and again as it resolves (CR 608.2b). An {X} counts as the value chosen for it.
fn instant_or_sorcery_spell_with_mana_value_4_or_less(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::instant_or_sorcery_spell_filter(q, asker, t) && matches!(t, Target::Object(id) if q.mana_value(id) <= 4)
}

/// "Copy target instant or sorcery spell with mana value 4 or less. You may choose new targets for the copy" (CR 707.10): the copy
/// helper makes the copy and offers the new targets.
pub static EXPANSION: CardDef = CardDef {
    spell: spell(&[target(instant_or_sorcery_spell_with_mana_value_4_or_less)], copy::copy_target_spell),
    ..oracle::EXPANSION
};

/// "Explosion deals X damage to any target. Target player draws X cards" (CR 107.3, 608.2c): X is read from the spell on the stack.
/// The damage goes to target 0 and the draw to target 1; an illegal target of one half does not stop the other (CR 608.2b).
fn explosion(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    damage_target(g, item, 0, u32::from(item.x));
    effects::target_player_draws(g, item, 1, u32::from(item.x));
    Ok(())
}

pub static EXPLOSION: CardDef = CardDef {
    spell: spell(&[targets::ANY, targets::PLAYER], explosion),
    ..oracle::EXPLOSION
};

pub static CARD: CardDef = CardDef { split: Some((&EXPANSION, &EXPLOSION)), ..oracle::EXPANSION_EXPLOSION };

pub static EXTRA: &[&CardDef] = &[&EXPANSION, &EXPLOSION];
