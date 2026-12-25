use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Players can't untap more than one nonbasic land during their untap steps" (CR 502.3): every player, its controller included.
fn applies_to_every_player(_: &dyn Query, _: &Asker, _: PlayerId) -> bool {
    true
}

/// A "nonbasic land" (CR 205.4a): a land without the supertype basic, whatever its land types.
fn nonbasic_land(q: &dyn Query, _: &Asker, id: ObjectId) -> bool {
    q.chars(id).is(CardType::Land) && !q.chars(id).supertypes.basic
}

pub static CARD: CardDef = CardDef {
    untap_limits: &[UntapLimit { applies: applies_to_every_player, permanents: nonbasic_land, amount: 1 }],
    ..oracle::WINTER_MOON
};
