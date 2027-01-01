use cantrip_api::*;
use cantrip_mechanics::cost_reduction::{color, may_pay_two_life_for_one_mana};
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// Vigilance is a core keyword. "As an additional cost to cast white permanent spells, you may pay 2 life. Those spells cost {W}
/// less to cast if you paid life this way. This effect reduces only the amount of white mana you pay." (CR 601.2b, 601.2f,
/// 118.8). "Whenever you cast a white permanent spell, create a 1/1 white Soldier creature token." (CR 603.2, 111.1)
pub static CARD: CardDef = CardDef {
    labels: &["Cast without paying life", "Pay 2 life: {W} less"],
    cost_options: &[may_pay_two_life_for_one_mana::<{ color(Color::White) }>()],
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, triggers::you_cast_a_permanent_spell_of_color::<{ color(Color::White) }>),
        tokens::create_soldiers::<1>,
        "Whenever you cast a white permanent spell, create a 1/1 white Soldier creature token.",
    )],
    ..oracle::DEFILER_OF_FAITH
};

pub static EXTRA: &[&CardDef] = &[&tokens::SOLDIER];
