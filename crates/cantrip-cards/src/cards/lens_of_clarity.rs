use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Face-down creatures you don't control" (CR 708.5): asked of each face-down permanent as it is now. Face-down spells stay hidden
/// (the ruling): the rule is about permanents alone.
fn creature_you_dont_control(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    q.state().obj(id).controller != asker.controller && q.chars(id).is(CardType::Creature)
}

pub static CARD: CardDef = CardDef {
    play_rules: &[PlayRule::LookAtLibraryTop, PlayRule::LookAtFaceDown(creature_you_dont_control)],
    ..oracle::LENS_OF_CLARITY
};
