use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

/// "If you control no tapped lands" (CR 603.4): asked as it triggers and again as it resolves.
fn you_control_no_tapped_lands(q: &dyn Query, asker: &Asker) -> bool {
    !q.permanents_of(asker.controller).into_iter().any(|id| q.obj(id).tapped && q.chars(id).is(CardType::Land))
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        effects::two_plus_one_counters_on_this,
        "When this creature enters, if you control no tapped lands, put two +1/+1 counters on it.",
    )
    .condition(you_control_no_tapped_lands)],
    ..oracle::MARTYRS_SOUL
};
