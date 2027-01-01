use cantrip_api::*;
use cantrip_mechanics::cost_reduction::{color, may_pay_two_life_for_one_mana};
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// Flying is a core keyword. "As an additional cost to cast blue permanent spells, you may pay 2 life. Those spells cost {U} less
/// to cast if you paid life this way. This effect reduces only the amount of blue mana you pay." (CR 601.2b, 601.2f, 118.8).
/// "Whenever you cast a blue permanent spell, draw a card." (CR 603.2, 121.1).
pub static CARD: CardDef = CardDef {
    labels: &["Cast without paying life", "Pay 2 life: {U} less"],
    cost_options: &[may_pay_two_life_for_one_mana::<{ color(Color::Blue) }>()],
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, triggers::you_cast_a_permanent_spell_of_color::<{ color(Color::Blue) }>),
        |g, item| effects::draw(g, item, 1),
        "Whenever you cast a blue permanent spell, draw a card.",
    )],
    ..oracle::DEFILER_OF_DREAMS
};
