use cantrip_api::*;
use cantrip_mechanics::cost_reduction::{color, may_pay_two_life_for_one_mana};
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// Trample is a core keyword. "As an additional cost to cast green permanent spells, you may pay 2 life. Those spells cost {G} less
/// to cast if you paid life this way. This effect reduces only the amount of green mana you pay." (CR 601.2b, 601.2f, 118.8).
/// "Whenever you cast a green permanent spell, put a +1/+1 counter on each creature you control." (CR 603.2, 122.1).
pub static CARD: CardDef = CardDef {
    labels: &["Cast without paying life", "Pay 2 life: {G} less"],
    cost_options: &[may_pay_two_life_for_one_mana::<{ color(Color::Green) }>()],
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, triggers::you_cast_a_permanent_spell_of_color::<{ color(Color::Green) }>),
        effects::plus_one_counter_on_each_creature_you_control,
        "Whenever you cast a green permanent spell, put a +1/+1 counter on each creature you control.",
    )],
    ..oracle::DEFILER_OF_VIGOR
};
