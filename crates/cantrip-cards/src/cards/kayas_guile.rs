use cantrip_api::*;
use cantrip_mechanics::{effects, entwine, tokens};
use cantrip_oracle as oracle;

/// Two different modes (CR 700.2d), or all four entwined (CR 702.42a). In the printed order the creatures are sacrificed first, so their
/// cards are in the graveyards that are exiled next (CR 702.42b).
static MODAL: ModalDef = entwine::modal(&[
    mode(effects::each_opponent_sacrifices_creatures::<1>, "Each opponent sacrifices a creature of their choice."),
    mode(effects::exile_all_opponents_graveyards, "Exile all opponents' graveyards."),
    mode(tokens::create_a_white_and_black_spirit, "Create a 1/1 white and black Spirit creature token with flying."),
    mode(effects::gain_life_amount::<4>, "You gain 4 life."),
])
.choose(2, 2);

/// "Entwine {3}" (CR 702.42a).
pub static CARD: CardDef = CardDef {
    spell: Some(SpellDef::MODAL),
    modal: Some(&MODAL),
    optional_cost: Some(entwine::cost(cost("{3}"))),
    labels: &["Cast without entwine (choose two)", "Entwine {3} (choose all)"],
    ..oracle::KAYAS_GUILE
};

pub static EXTRA: &[&CardDef] = &[&tokens::WHITE_BLACK_FLYING_SPIRIT];
