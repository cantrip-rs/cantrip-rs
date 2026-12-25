use cantrip_api::*;
use cantrip_mechanics::select::{self, part};
use cantrip_mechanics::{library, targets, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "SearchLibrary",
    "search your library for a card named Galactus, Devourer of Worlds?",
    "Reveal it and put it into your hand, then shuffle",
    "Search",
    "Don't search",
);

/// "A card named Galactus, Devourer of Worlds" (CR 201.2a): by the name the card has, whether or not the game has a card of it.
fn named_galactus_devourer_of_worlds(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    Verdict::each(choice, |card| library::object_names(q, card).contains(&"Galactus, Devourer of Worlds"))
}

/// "You may search your library for a card named Galactus, Devourer of Worlds, reveal it, put it into your hand, then shuffle" (CR
/// 701.23): declining searches and shuffles nothing.
fn may_search_for_galactus(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if library::ask_may_search(g, item.controller, item.object, &ASK)? {
        let rule = select::cards(select::up_to(1))
            .with(part(&(named_galactus_devourer_of_worlds as SelectFn), 0, ""))
            .called("card named Galactus, Devourer of Worlds");
        library::find_to_hand(g, item.controller, item.object, rule, true)?;
    }
    Ok(())
}

/// "Until the end of your next turn, target creature attacks that player each combat if able" (CR 508.1d, 611.2a): a requirement on
/// the target to attack the player who was dealt the damage and no one else, obeyed in every combat until that turn ends. It asks
/// nothing when the creature can't attack that player, such as when that player controls it.
fn target_creature_attacks_that_player_until_the_end_of_your_next_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let (Some(player), Some(creature)) = (item.subject.player(), targets::object(g, item, 0)) else { return Ok(()) };
    let rule = EffectKind::MustAttackAt(Target::Player(player));
    g.add_effect(item.object, creature, rule, Duration::EndOfNextTurnOf(item.controller));
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            may_search_for_galactus,
            "When Silver Surfer enters, you may search your library for a card named Galactus, Devourer of Worlds, reveal it, put it into your hand, then shuffle.",
        ),
        triggered(
            triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
            target_creature_attacks_that_player_until_the_end_of_your_next_turn,
            "Whenever Silver Surfer deals combat damage to a player, until the end of your next turn, target creature attacks that player each combat if able.",
        )
        .targets(&[targets::CREATURE]),
    ],
    ..oracle::SILVER_SURFER_GALACTUSS_HERALD
};
