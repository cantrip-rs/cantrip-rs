use cantrip_api::*;
use cantrip_mechanics::{choose, effects, select, triggers::{THIS_ENTERS, THIS_LEAVES}};
use cantrip_oracle as oracle;

static EXILE: Question = Question::new("Exile", "exile another creature you control?", "If you don't, sacrifice this creature if you control it", "Exile one", "Don't exile").no_default();

/// "When this creature enters, sacrifice it unless you exile a creature you control other than this creature." The exile is the
/// ability's own choice, not a cost paid as it resolves (a resolution-time exile cost records no link), so the creature exiled is
/// linked to this one (CR 607.2a) and the second ability returns it when this leaves. A player who has no other creature, or who
/// declines, sacrifices this creature.
fn exile_another_creature_or_sacrifice(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let eligible: Vec<ObjectId> = g.permanents_of(you).into_iter().filter(|&id| id != item.object && g.chars(id).is(CardType::Creature) && g.can_exile(id)).collect();
    if !eligible.is_empty() && effects::ask_may(g, you, item.object, Purpose::Ask(&EXILE))? {
        let chosen = choose::select(g, you, item.object, Purpose::Exile, eligible, select::Selection::new(select::exactly(1)).called("creature"))?;
        if !chosen.is_empty() {
            g.exile_with(&chosen, g.linked(item), false);
            return Ok(());
        }
    }
    g.sacrifice(you, &[item.object]);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ENTERS,
            exile_another_creature_or_sacrifice,
            "When this creature enters, sacrifice it unless you exile a creature you control other than this creature.",
        ),
        triggered(
            THIS_LEAVES,
            effects::return_exiled_to_battlefield,
            "When this creature leaves the battlefield, return the exiled card to the battlefield under its owner's control.",
        ),
    ],
    ..oracle::WORMFANG_DRAKE
};
