use cantrip_api::*;
use cantrip_mechanics::cost_reduction::{color, may_pay_two_life_for_one_mana};
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

fn target_gets_and_gains_menace(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::targets_get_and_gain(g, item, 1, 1, Keyword::Menace)
}

/// Menace is a core keyword. "As an additional cost to cast black permanent spells, you may pay 2 life. Those spells cost {B} less
/// to cast if you paid life this way. This effect reduces only the amount of black mana you pay." (CR 601.2b, 601.2f, 118.8).
pub static CARD: CardDef = CardDef {
    labels: &["Cast without paying life", "Pay 2 life: {B} less"],
    cost_options: &[may_pay_two_life_for_one_mana::<{ color(Color::Black) }>()],
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, triggers::you_cast_a_permanent_spell_of_color::<{ color(Color::Black) }>),
        target_gets_and_gains_menace,
        "Whenever you cast a black permanent spell, target creature you control gets +1/+1 and gains menace until end of turn.",
    )
    .targets(&[targets::CREATURE_YOU_CONTROL])],
    ..oracle::DEFILER_OF_FLESH
};
