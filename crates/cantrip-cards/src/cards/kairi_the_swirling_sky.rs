use cantrip_api::*;
use cantrip_mechanics::{effects, library, select, targets, triggers};
use cantrip_oracle as oracle;

static MODAL: ModalDef = modes(&[
    mode(
        effects::return_each_target_to_hand,
        "Return any number of target nonland permanents with total mana value 6 or less to their owners' hands.",
    )
    .targets(&[TargetSpec { min: 0, max: TargetSpec::ANY_NUMBER, ..targets::NONLAND_PERMANENT }
        .together(select::total_mana_value_at_most(6))
        .labelled("Nonland permanents to return to their owners' hands")]),
    mode(
        |g, item| library::mill_then_return_a_card(g, item, 6, select::instant_or_sorcery_cards(select::up_to(2))),
        "Mill six cards, then return up to two instant and/or sorcery cards from your graveyard to your hand.",
    ),
]);

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggers::ward::<3>("ward {3}"),
        modal_triggered(
            triggers::THIS_DIES,
            &MODAL,
            "When Kairi dies, choose one \u{2014}\n\u{2022} Return any number of target nonland permanents with total mana value 6 or less to their owners' hands.\n\u{2022} Mill six cards, then return up to two instant and/or sorcery cards from your graveyard to your hand.",
        ),
    ],
    ..oracle::KAIRI_THE_SWIRLING_SKY
};
