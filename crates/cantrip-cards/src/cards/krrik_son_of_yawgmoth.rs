use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "For each {B} in a cost, you may pay 2 life rather than pay that mana" (CR 601.2h): for its controller as each cost is paid,
/// so a K'rrik another player gained control of serves them, and an opponent's serves nobody else. {B} is a mana symbol, not a
/// color word: the text-changing effects that change colors replace color words used as color words (CR 612.2, Sleight of
/// Mind's "one color word with another"), so none changes it; the trigger's "black" is a word and is read through them.
fn you_pay(_: &dyn Query, asker: &Asker, payer: PlayerId) -> bool {
    payer == asker.controller
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, triggers::you_cast_a_spell_of_color::<{ Color::Black as u8 }>),
        effects::plus_one_counter_on_this,
        "Whenever you cast a black spell, put a +1/+1 counter on K'rrik.",
    )],
    life_for_symbols: &[LifeForSymbol { color: Color::Black, life: 2, payer: you_pay }],
    ..oracle::KRRIK_SON_OF_YAWGMOTH
};
