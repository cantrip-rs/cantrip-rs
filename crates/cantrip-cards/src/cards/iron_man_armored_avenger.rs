use cantrip_api::*;
use cantrip_mechanics::{effects, modified, targets, triggers};
use cantrip_oracle as oracle;

/// "Other attacking modified creatures gain flying until end of turn" (CR 611.2c, 702.9, 700.9): the creatures attacking as the
/// ability resolves other than Iron Man that are modified then, whoever controls them; none that attack later.
fn other_attacking_modified_creatures_gain_flying(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let source = item.object;
    effects::attacking_creatures_where_gain(g, source, Keywords::of(&[Keyword::Flying]), move |g, id| id != source && modified::is_modified(g, id));
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOU_DRAW_A_CARD,
            effects::plus_one_counters_on_target::<1>,
            "Whenever you draw a card, put a +1/+1 counter on target creature.",
        )
        .targets(&[targets::CREATURE]),
        triggered(
            triggers::THIS_ATTACKS,
            other_attacking_modified_creatures_gain_flying,
            "Whenever Iron Man attacks, other attacking modified creatures gain flying until end of turn.",
        ),
    ],
    ..oracle::IRON_MAN_ARMORED_AVENGER
};
