use cantrip_api::*;
use cantrip_mechanics::{effects, statics, triggers};
use cantrip_oracle as oracle;

/// "This creature has deathtouch as long as you control three or more artifacts." (CR 604.1, 613.1f)
fn itself_while_you_control_three_artifacts(view: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    affected == source && statics::artifacts_you_control(view, source) >= 3
}

/// "You gain 1 life. If this is the first time this ability has resolved this turn, put a +1/+1 counter on this creature."
/// This turn's history counts the ability's earlier resolutions.
fn gain_one_and_grow_the_first_time(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let first = g.history().resolutions(item) == 0;
    effects::gain_life(g, item, 1)?;
    g.end_sentence();
    if first {
        g.add_counters(item.object, CounterKind::PlusOne, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::ARTIFACT_YOU_CONTROL_ENTERS,
        gain_one_and_grow_the_first_time,
        "Whenever an artifact you control enters, you gain 1 life. If this is the first time this ability has resolved this turn, put a +1/+1 counter on this creature.",
    )],
    statics: &[static_ability(
        Layer::Ability,
        itself_while_you_control_three_artifacts,
        statics::have_deathtouch,
        "This creature has deathtouch as long as you control three or more artifacts.",
    )],
    ..oracle::TEETHING_WURMLET
};
