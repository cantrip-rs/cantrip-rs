use cantrip_api::*;
use cantrip_mechanics::statics::{have_flying, itself, plus_pt};
use cantrip_oracle as oracle;

/// "As long as you have 30 or more life and an opponent has 10 or less life" (CR 102.2): the controller's life and the life of any one
/// of its opponents, each as the layers are applied.
fn you_have_thirty_and_an_opponent_has_ten_or_less(view: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    let state = view.state();
    let you = view.controller(source);
    itself(view, source, affected, so_far) && state.player(you).life >= 30 && state.opponents(you).any(|p| state.player(p).life <= 10)
}

const TEXT: &str = "As long as you have 30 or more life and an opponent has 10 or less life, this creature gets +6/+6 and has flying.";

pub static CARD: CardDef = CardDef {
    protection: ColorSet::of(Color::White).with(Color::Black),
    statics: &[
        // One ability in two layers (CR 613.6): flying in layer 6, the +6/+6 in layer 7c.
        static_ability(Layer::Ability, you_have_thirty_and_an_opponent_has_ten_or_less, have_flying, TEXT),
        static_ability(Layer::PtModify, you_have_thirty_and_an_opponent_has_ten_or_less, plus_pt::<6, 6>, TEXT).continues(),
    ],
    ..oracle::BLOOD_BARON_OF_VIZKOPA
};
