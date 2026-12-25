use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens, triggers};
use cantrip_oracle as oracle;

static MODAL: ModalDef = modes(&[
    mode(tokens::create_birds::<1>, "Create a 1/1 white Bird creature token with flying."),
    mode(effects::return_first_target_to_hand, "Return another target nonland permanent to its owner's hand.")
        .targets(&[target(targets::other_nonland_permanent_filter)]),
    mode(effects::draw_a_card, "Draw a card."),
]);

pub static CARD: CardDef = CardDef {
    abilities: &[modal_triggered(
        triggers::THIS_ENTERS,
        &MODAL,
        "When this creature enters, choose one \u{2014} Create a 1/1 white Bird creature token with flying; or return another target nonland permanent to its owner's hand; or draw a card.",
    )],
    ..oracle::AETHER_CHANNELER
};

pub static EXTRA: &[&CardDef] = &[&tokens::BIRD];
