use cantrip_api::*;
use cantrip_oracle as oracle;

/// "As you cascade": the player cascading is this permanent's controller.
fn as_you_cascade(_: &dyn Query, me: &Asker, player: PlayerId) -> bool {
    me.controller == player
}

/// "As you cascade, you may put a land card from among the exiled cards onto the battlefield tapped" (CR 702.85a): asked by the
/// cascade itself of Averna's controller, after the last card is exiled and before they decide whether to cast the nonland
/// card. It is no land play (ruling 2020-11-10).
pub static CARD: CardDef = CardDef {
    cascade_lands: &[as_you_cascade],
    ..oracle::AVERNA_THE_CHAOS_BLOOM
};
