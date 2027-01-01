use cantrip_api::*;
use cantrip_mechanics::cost_reduction::{color, may_pay_two_life_for_one_mana};
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// First strike is a core keyword. "As an additional cost to cast red permanent spells, you may pay 2 life. Those spells cost {R}
/// less to cast if you paid life this way. This effect reduces only the amount of red mana you pay." (CR 601.2b, 601.2f, 118.8).
/// "Whenever you cast a red permanent spell, this creature deals 1 damage to any target." (CR 603.2, 120.3).
pub static CARD: CardDef = CardDef {
    labels: &["Cast without paying life", "Pay 2 life: {R} less"],
    cost_options: &[may_pay_two_life_for_one_mana::<{ color(Color::Red) }>()],
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, triggers::you_cast_a_permanent_spell_of_color::<{ color(Color::Red) }>),
        effects::damage_first_target::<1>,
        "Whenever you cast a red permanent spell, this creature deals 1 damage to any target.",
    )
    .targets(&[targets::ANY])],
    ..oracle::DEFILER_OF_INSTINCT
};
