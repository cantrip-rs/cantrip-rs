use cantrip_api::*;
use cantrip_mechanics::statics::base_pt;
use cantrip_mechanics::{copy, level_up, targets};
use cantrip_oracle as oracle;

/// "Copy target instant or sorcery spell. You may choose new targets for the copy." (CR 707.10): one copy.
fn copy_once(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    copy::copy_target_spell(g, item)
}

/// "... Copy target instant or sorcery spell twice ..." (CR 707.10): two copies, one instruction, each with its own new targets.
fn copy_twice(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(spell) = targets::object(g, item, 0) else { return Ok(()) };
    g.copy_spell_times(spell, item.controller, true, 2)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        level_up::ability(mana("{1}{U}"), "Level up {1}{U}"),
        ability(cost("{U}{U}").and(TAP), copy_once, "{U}{U}, {T}: Copy target instant or sorcery spell. You may choose new targets for the copy.")
            .targets(&[targets::INSTANT_OR_SORCERY_SPELL])
            .condition(level_up::band_condition::<2, 3>),
        ability(cost("{U}{U}").and(TAP), copy_twice, "{U}{U}, {T}: Copy target instant or sorcery spell twice. You may choose new targets for the copies.")
            .targets(&[targets::INSTANT_OR_SORCERY_SPELL])
            .condition(level_up::band_condition::<4, { i32::MAX }>),
    ],
    statics: &[
        static_ability(Layer::PtSet, level_up::this_in_band::<2, 3>, base_pt::<2, 4>, "LEVEL 2-3: 2/4"),
        static_ability(Layer::PtSet, level_up::this_in_band::<4, { i32::MAX }>, base_pt::<2, 5>, "LEVEL 4+: 2/5"),
    ],
    ..oracle::ECHO_MAGE
};
