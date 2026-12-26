use cantrip_api::*;
use cantrip_mechanics::library::{self, Rest};
use cantrip_mechanics::statics::{have_haste, have_trample, your_creatures};
use cantrip_mechanics::{effects, select, tokens};
use cantrip_oracle as oracle;

/// "−2: Look at the top six cards of your library. You may reveal a creature card from among them and put it into your hand. If it's
/// legendary, you gain 3 life. Put the rest on the bottom of your library in a random order." The life comes before the rest leave the
/// top (CR 608.2c): with Lich the cards drawn instead are among those looked at.
fn find_a_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    library::look_at_top_select_then(g, you, item.object, 6, select::creature_cards(select::up_to(1)), true, Rest::BottomRandom, |g, taken| {
        if taken.iter().any(|&card| g.chars(card).supertypes.legendary) {
            g.gain_life(you, 3);
        }
        Ok(())
    })?;
    Ok(())
}

fn emblem(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_emblem(g, item.controller, &EMBLEM);
    Ok(())
}

fn have_trample_and_haste(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    have_trample(view, source, chars);
    have_haste(view, source, chars);
}

/// "For each differently named dungeon you've completed" (CR 309.7): the distinct names among all this player completed this game,
/// before the emblem or after it.
fn plus_two_for_each_dungeon(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let completed = EventQuery::kind(EventMask::DUNGEON_COMPLETED).player(view.controller(source));
    let mut names: Vec<&str> = view
        .history()
        .select(completed)
        .filter_map(|record| match record.event {
            Event::DungeonCompleted { dungeon, .. } => Some(view.cards().get(dungeon).name),
            _ => None,
        })
        .collect();
    names.sort_unstable();
    names.dedup();
    let bonus = 2 * names.len() as i32;
    chars.power = chars.power.map(|power| power + bonus);
    chars.toughness = chars.toughness.map(|toughness| toughness + bonus);
}

const TEXT: &str = "Creatures you control have trample and haste and get +2/+2 for each differently named dungeon you've completed.";

pub static EMBLEM: CardDef = CardDef {
    name: "Ellywick Tumblestrum emblem",
    has_cost: false,
    statics: &[
        static_ability(Layer::Ability, your_creatures, have_trample_and_haste, TEXT),
        static_ability(Layer::PtModify, your_creatures, plus_two_for_each_dungeon, TEXT),
    ],
    text: TEXT,
    ..CardDef::BLANK
};

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(1), effects::venture_into_the_dungeon, "+1: Venture into the dungeon."),
        ability(
            loyalty(-2),
            find_a_creature,
            "\u{2212}2: Look at the top six cards of your library. You may reveal a creature card from among them and put it into your hand. If it's legendary, you gain 3 life. Put the rest on the bottom of your library in a random order.",
        ),
        ability(
            loyalty(-7),
            emblem,
            "\u{2212}7: You get an emblem with \"Creatures you control have trample and haste and get +2/+2 for each differently named dungeon you've completed.\"",
        ),
    ],
    ..oracle::ELLYWICK_TUMBLESTRUM
};

pub static EXTRA: &[&CardDef] = &[&EMBLEM];
