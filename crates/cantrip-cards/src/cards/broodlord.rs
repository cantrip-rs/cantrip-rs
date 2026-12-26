use cantrip_api::*;
use cantrip_mechanics::{counters_divided, ravenous, targets, triggers};
use cantrip_oracle as oracle;

/// The divided total is this creature's own X (CR 107.3m), read as the ability is put on the stack (CR 601.2d): the counters
/// it enters with are fixed then, and they are what is distributed. It is not the ability's X, which is 0.
fn x_of_this(q: &dyn Query, asker: &Asker, _: u32) -> u32 {
    u32::from(q.state().obj(asker.source).x)
}

/// "Brood Telepathy \u{2014} Distribute X +1/+1 counters among any number of other target creatures you control" (CR 122.1,
/// 601.2d): each target still legal gets its share, all put on at once (CR 608.2b). Zero targets puts nothing.
fn brood_telepathy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    counters_divided(g, item, CounterKind::PlusOne);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(ravenous::enters),
    abilities: &[
        ravenous::draw_trigger("When Broodlord enters, if X is 5 or more, draw a card."),
        triggered(
            triggers::THIS_ENTERS,
            brood_telepathy,
            "Brood Telepathy \u{2014} When this creature enters, distribute X +1/+1 counters among any number of other target creatures you control.",
        )
        .targets(&[TargetSpec { min: 0, max: TargetSpec::ANY_NUMBER, ..targets::OTHER_CREATURE_YOU_CONTROL }])
        .divide(Divide { total: TargetSpec::COUNTED, reads: Some(x_of_this) }),
    ],
    ..oracle::BROODLORD
};
