use cantrip_api::*;
use cantrip_mechanics::{effects, lands, triggers};
use cantrip_oracle as oracle;

/// "You may pay {1} and 1 life. If you do, draw a card." (CR 608.2d, 118.12, 119.4): one payment, paid whole or not at all.
fn pay_one_and_one_life_to_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::may_pay_to_draw(g, item, cost("{1}").and(life(1)))
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::this_or_another_of_subtype_you_control_dies::<{ lands::sub(Subtype::Elf) }>),
        pay_one_and_one_life_to_draw,
        "Whenever Miara or another Elf you control dies, you may pay {1} and 1 life. If you do, draw a card.",
    )],
    ..oracle::MIARA_THORN_OF_THE_GLADE
};
