use cantrip_api::*;
use cantrip_mechanics::{effects, exchange, select, targets};
use cantrip_oracle as oracle;

/// "Nonbasic, noncreature permanent": a basic land is neither (CR 205.4c), and any other permanent that isn't a creature is.
fn nonbasic_noncreature_permanent(q: &dyn Query, _: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if targets::permanent(q, id) && !q.chars(id).supertypes.basic && !q.chars(id).is(CardType::Creature))
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(1, exchange::may_exchange_control_of_two_targets, "I \u{2014} You may exchange control of two target creatures.")
            .targets(&[targets::CREATURE.between(2, 2)]),
        chapter(2, exchange::may_exchange_control_of_two_targets, "II \u{2014} You may exchange control of two target nonbasic, noncreature permanents that share a card type.")
            .targets(&[target(nonbasic_noncreature_permanent).between(2, 2).together(select::SHARE_A_CARD_TYPE)]),
        chapter(3, effects::target_player_loses_n_life_you_gain_n::<3>, "III \u{2014} Target player loses 3 life and you gain 3 life.")
            .targets(&[targets::PLAYER]),
    ],
    ..oracle::THE_TRICKSTER_GODS_HEIST
};
