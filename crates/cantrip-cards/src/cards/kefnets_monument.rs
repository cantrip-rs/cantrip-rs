use cantrip_api::*;
use cantrip_mechanics::{cost_reduction, effects, targets, triggers::CREATURE_SPELL_YOU_CAST};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    cost_changes: &[cost_reduction::colored_creature_spells_you_cast_cost_one_less::<{ cost_reduction::color(Color::Blue) }>],
    abilities: &[triggered(
        CREATURE_SPELL_YOU_CAST,
        effects::target_doesnt_untap_during_its_controllers_next_untap_step,
        "Whenever you cast a creature spell, target creature an opponent controls doesn't untap during its controller's next untap step.",
    )
    .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS])],
    ..oracle::KEFNETS_MONUMENT
};
