use cantrip_api::*;
use cantrip_mechanics::{effects, partner_with, tokens, triggers};
use cantrip_oracle as oracle;

/// "you gain 1 life and create a Blood token" (CR 119.3, 111.10g): both go to the controller of Kamber on the one trigger, which
/// is "whenever a creature an opponent controls dies" (CR 700.4).
fn gain_one_life_and_create_a_blood(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::gain_one_life(g, item)?;
    tokens::create_blood(g, item.controller)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        partner_with!(
            "Laurine, the Diversion",
            "Partner with Laurine, the Diversion (When this creature enters, target player may put Laurine into their hand from their library, then shuffle.)"
        ),
        triggered(
            triggers::CREATURE_AN_OPPONENT_CONTROLS_DIES,
            gain_one_life_and_create_a_blood,
            "Whenever a creature an opponent controls dies, you gain 1 life and create a Blood token.",
        ),
    ],
    ..oracle::KAMBER_THE_PLUNDERER
};

pub static EXTRA: &[&CardDef] = &[&tokens::BLOOD];
