use cantrip_api::*;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

/// "Two permanents" (CR 502.3, 110.1): a permanent of any kind counts, a token too, not only a land.
fn any_permanent(_: &dyn Query, _: &Asker, _: ObjectId) -> bool {
    true
}

pub static CARD: CardDef = CardDef {
    untap_limits: &[UntapLimit { applies: statics::every_player_while_this_is_untapped, permanents: any_permanent, amount: 2 }],
    ..oracle::STATIC_ORB
};
