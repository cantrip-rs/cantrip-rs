use cantrip_api::*;
use cantrip_mechanics::{choose, goad, select, tokens};
use cantrip_oracle as oracle;

/// "Each player creates three tapped 1/1 white Warrior creature tokens. The tokens are goaded for as long as this Saga remains on the
/// battlefield." (CR 111.2, 701.15b, 611.2b): the tokens enter together, and the Saga's controller is the goader of them all, their
/// own too. If the Saga is gone already, none is goaded.
fn each_player_creates_goaded_warriors(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let warrior = g.card_id(&tokens::WARRIOR_WHITE);
    let warriors: Vec<(CardId, PlayerId)> = g.state().apnap().flat_map(|player| [(warrior, player); 3]).collect();
    let created = g.create_tokens_worded(&warriors, true, None, g.words(item.object))?;
    instruction(g, |g| {
        for warrior in created {
            goad::goad_for(g, item, warrior, Duration::WhileSourceOnBattlefield);
        }
    });
    Ok(())
}

/// The permanents that are Warriors, the subtype read through the words of the Saga's text (CR 109.2, 612.2).
fn warriors(g: &dyn Game, item: &StackItem) -> Vec<ObjectId> {
    let warrior = g.words(item.object).subtype(Subtype::Warrior);
    g.state().battlefield().iter().copied().filter(|&id| g.chars(id).has_subtype(warrior)).collect()
}

/// "Put a +1/+1 counter on each Warrior creature." (CR 608.2c): every player's.
fn a_counter_on_each_warrior_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures = warriors(g, item).into_iter().filter(|&id| g.chars(id).is(CardType::Creature));
    let counters: Vec<(ObjectId, CounterKind, i32)> = creatures.map(|id| (id, CounterKind::PlusOne, 1)).collect();
    g.add_counters_together(&counters);
    Ok(())
}

/// "You may exile a nontoken creature you control. When you do, exile all Warriors." (CR 603.12): the second sentence is a triggered
/// ability of its own, made if a creature was exiled.
fn may_exile_a_creature_to_exile_all_warriors(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let one = select::nontoken_creature_permanents(select::up_to(1));
    let yours = g.permanents_of(you);
    let chosen = choose::select(g, you, item.object, Purpose::Exile, yours, one)?;
    if !chosen.is_empty() && !g.exile_all(&chosen).is_empty() {
        g.reflexive_trigger(item.object, you, AbilityRef::delayed(item.ability.card, 0), Target::None);
    }
    Ok(())
}

/// "Exile all Warriors": every permanent that is one, creature or not, all at once.
fn exile_all_warriors(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let all = warriors(g, item);
    g.exile_all(&all);
    Ok(())
}

const COUNTERS: &str = "II, III \u{2014} Put a +1/+1 counter on each Warrior creature.";

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(
            1,
            each_player_creates_goaded_warriors,
            "I \u{2014} Each player creates three tapped 1/1 white Warrior creature tokens. The tokens are goaded for as long as this Saga remains on the battlefield.",
        ),
        chapter(2, a_counter_on_each_warrior_creature, COUNTERS),
        chapter(3, a_counter_on_each_warrior_creature, COUNTERS),
        chapter(4, may_exile_a_creature_to_exile_all_warriors, "IV \u{2014} You may exile a nontoken creature you control. When you do, exile all Warriors."),
    ],
    delayed: &[delayed_trigger(exile_all_warriors, "When you do, exile all Warriors.")],
    ..oracle::THE_WAR_GAMES
};

pub static EXTRA: &[&CardDef] = &[&tokens::WARRIOR_WHITE];
