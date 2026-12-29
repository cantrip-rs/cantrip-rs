use cantrip_api::*;
use cantrip_mechanics::{double, targets};
use cantrip_oracle as oracle;

static MODAL: ModalDef = modes(&[
    mode(double::each_kind_of_counter_on_each_target, "Double the number of each kind of counter on target permanent.").targets(&[targets::PERMANENT]),
    mode(
        |g, item| {
            double::each_kind_of_counter_of(g, item.controller);
            Ok(())
        },
        "Double the number of each kind of counter you have.",
    ),
]);

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add_any_color(1), "{T}: Add one mana of any color."),
        modal_ability(
            cost("{4}, {T}"),
            &MODAL,
            "{4}, {T}: Choose one. Activate only as a sorcery.\n\u{2022} Double the number of each kind of counter on target permanent.\n\u{2022} Double the number of each kind of counter you have.",
        )
        .sorcery_speed(),
    ],
    ..oracle::AETHERIC_AMPLIFIER
};
