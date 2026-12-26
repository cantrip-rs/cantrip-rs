use cantrip_api::*;
use cantrip_mechanics::library::{self, Rest};
use cantrip_mechanics::{choose_color_among, select, tokens, triggers};
use cantrip_oracle as oracle;

/// "+1: Add {R} or {G}. If that mana is spent on a creature spell, it gains riot." The mana may be spent on anything; what it does to a
/// creature spell rides on it (CR 106.6a), and the permanent the spell becomes keeps the riot (CR 400.7a), which its controller chooses for as it
/// enters (CR 702.136a).
fn riot_mana(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let color = choose_color_among(g, item.controller, item.object, ColorSet::of(Color::Red).with(Color::Green), ColorUse::AddMana)?;
    g.add_restricted_mana(item.controller, color.mana(), 1, ManaRestriction::GainsRiot);
    Ok(())
}

fn up_to_two_creature_cards(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::look_at_top_select(g, item.controller, item.object, 4, select::creature_cards(select::up_to(2)), true, Rest::BottomRandom)?;
    Ok(())
}

fn emblem(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_emblem(g, item.controller, &EMBLEM);
    Ok(())
}

fn create_a_beast(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::BEAST_4_4_RED_GREEN_TRAMPLE, 1)?;
    Ok(())
}

pub static EMBLEM: CardDef = CardDef {
    name: "Domri, Chaos Bringer emblem",
    has_cost: false,
    abilities: &[triggered(triggers::EACH_END_STEP, create_a_beast, "At the beginning of each end step, create a 4/4 red and green Beast creature token with trample.")],
    text: "At the beginning of each end step, create a 4/4 red and green Beast creature token with trample.",
    ..CardDef::BLANK
};

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(1), riot_mana, "+1: Add {R} or {G}. If that mana is spent on a creature spell, it gains riot. (It enters with your choice of a +1/+1 counter or haste.)").produces_mana(),
        ability(
            loyalty(-3),
            up_to_two_creature_cards,
            "\u{2212}3: Look at the top four cards of your library. You may reveal up to two creature cards from among them and put them into your hand. Put the rest on the bottom of your library in a random order.",
        ),
        ability(loyalty(-8), emblem, "\u{2212}8: You get an emblem with \"At the beginning of each end step, create a 4/4 red and green Beast creature token with trample.\""),
    ],
    ..oracle::DOMRI_CHAOS_BRINGER
};

pub static EXTRA: &[&CardDef] = &[&EMBLEM, &tokens::BEAST_4_4_RED_GREEN_TRAMPLE];
