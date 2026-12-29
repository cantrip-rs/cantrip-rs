use cantrip_api::*;
use cantrip_mechanics::{effects, history, triggers};
use cantrip_oracle as oracle;

/// "Add X mana of any one color, where X is the number of soul counters on this artifact" (CR 107.3i, 106.4): counted as it is
/// activated and resolves; with none it adds no mana.
fn one_for_each_soul_counter(g: &mut dyn Game, asker: &Asker, color: Option<Color>) -> Result<(), Suspend> {
    if let Some(color) = color {
        let x = g.obj(asker.source).counters(CounterKind::Soul).max(0) as u32;
        g.add_mana(asker.controller, color.mana(), x);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        // The intervening "if" (CR 603.4): asked as the end step begins, so a creature that dies during it comes too late (the ruling).
        triggered(
            triggers::EACH_END_STEP,
            effects::counters_on_self::<{ CounterKind::Soul as usize }, 1>,
            "Morbid \u{2014} At the beginning of each end step, if a creature died this turn, put a soul counter on this artifact.",
        )
        .condition(history::a_creature_died_this_turn),
        mana_ability(
            TAP,
            add_by(one_for_each_soul_counter).choose_color().only_for(ManaRestriction::Subtypes(
                SubtypeSpells::of_any(&[Subtype::Demon, Subtype::Spirit]).or_spells(SpellKinds::INSTANT_OR_SORCERY),
            )),
            "{T}: Add X mana of any one color, where X is the number of soul counters on this artifact. Spend this mana only to cast instant, sorcery, Demon, and Spirit spells.",
        ),
    ],
    ..oracle::S_ANCE_BOARD
};
