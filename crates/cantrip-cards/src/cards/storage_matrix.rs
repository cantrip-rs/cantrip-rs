use cantrip_api::*;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

/// The labels name the types of the choice, in its order.
pub static CARD: CardDef = CardDef {
    untap_choices: &[UntapChoice {
        applies: statics::every_player_while_this_is_untapped,
        types: &[CardType::Artifact, CardType::Creature, CardType::Land],
    }],
    labels: &["artifact", "creature", "land"],
    ..oracle::STORAGE_MATRIX
};
