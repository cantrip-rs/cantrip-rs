use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::{targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "Equipped creature gets +1/+1 for each quest counter among permanents you control" (CR 613.4c, 122.1), as the `apply` of a
/// `Layer::PtModify` static: the quest counters on every permanent the Guide's controller controls, the equipped creature's
/// among them, are counted each time the layers are, so a counter put anywhere at all applies at once.
fn plus_one_per_quest_counter_among_your_permanents(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let controller = q.controller(source);
    let n: i32 = q
        .state()
        .battlefield()
        .iter()
        .filter(|&&id| q.controller(id) == controller)
        .map(|&id| q.state().obj(id).counters(CounterKind::Quest))
        .sum();
    chars.power = chars.power.map(|v| v + n);
    chars.toughness = chars.toughness.map(|v| v + n);
}

/// The colorless Book Equipment artifact token named Wasteland Survival Guide (CR 111.4, 301.5), made by Moira Brown's enters
/// ability, unattached. It has no mana cost or color; its equip cost is {1}.
pub static WASTELAND_SURVIVAL_GUIDE: CardDef = CardDef {
    name: "Wasteland Survival Guide",
    has_cost: false,
    types: TypeSet::of(&[CardType::Artifact]),
    subtypes: SubtypeSet::of(&[Subtype::Book, Subtype::Equipment]),
    abilities: &[equip(mana("{1}"), "Equip {1}")],
    statics: &[static_ability(
        Layer::PtModify,
        attached_object,
        plus_one_per_quest_counter_among_your_permanents,
        "Equipped creature gets +1/+1 for each quest counter among permanents you control.",
    )],
    text: "Equipped creature gets +1/+1 for each quest counter among permanents you control.\nEquip {1}",
    ..CardDef::BLANK
};

/// "When Moira Brown enters, create a colorless Book Equipment artifact token named Wasteland Survival Guide ..." (CR 111.1):
/// one Guide under the controller of the ability, not attached to anything.
fn create_wasteland_survival_guide(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &WASTELAND_SURVIVAL_GUIDE, 1)?;
    Ok(())
}

/// "Whenever you attack, put a quest counter on target nonland permanent you control" (CR 122.1, 608.2b): the target is checked as
/// it resolves, and nothing is put on if it has left the battlefield or changed control.
fn put_quest_counter_on_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = targets::object(g, item, 0) else { return Ok(()) };
    g.add_counters(permanent, CounterKind::Quest, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            create_wasteland_survival_guide,
            "When Moira Brown enters, create a colorless Book Equipment artifact token named Wasteland Survival Guide with \"Equipped creature gets +1/+1 for each quest counter among permanents you control\" and equip {1}.",
        ),
        triggered(
            triggers::YOU_ATTACK,
            put_quest_counter_on_target,
            "Whenever you attack, put a quest counter on target nonland permanent you control.",
        )
        .targets(&[targets::NONLAND_PERMANENT_YOU_CONTROL]),
    ],
    ..oracle::MOIRA_BROWN_GUIDE_AUTHOR
};

pub static EXTRA: &[&CardDef] = &[&WASTELAND_SURVIVAL_GUIDE];
