use cantrip_api::*;
use cantrip_mechanics::select::{self, up_to, Selection};
use cantrip_mechanics::{effects, lands, library, ninjutsu, targets, triggers};
use cantrip_oracle as oracle;

const SEARCH_FOR_A_NINJA: Question = Question::new(
    "SearchForNinja",
    "search your library for a Ninja card?",
    "You reveal it and put it into your hand, then shuffle",
    "Search",
    "Don't search",
);

/// "You may search your library for a Ninja card, reveal it, put it into your hand, then shuffle." (CR 701.23, 701.20a)
fn search_for_a_ninja(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let rule = Selection::new(up_to(1)).with(select::subtype_card(Subtype::Ninja)).called("Ninja");
    library::may_search_to_hand(g, item, &SEARCH_FOR_A_NINJA, rule)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ninjutsu::ninjutsu(
            mana("{2}{U}{U}"),
            "Ninjutsu {2}{U}{U} ({2}{U}{U}, Return an unblocked attacker you control to hand: Put this card onto the battlefield from your hand tapped and attacking.)",
        ),
        triggered(
            triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
            search_for_a_ninja,
            "Whenever Higure deals combat damage to a player, you may search your library for a Ninja card, reveal it, put it into your hand, then shuffle.",
        ),
        ability(cost("{2}"), effects::target_creature_cant_be_blocked_this_turn, "{2}: Target Ninja creature can't be blocked this turn.")
            .targets(&[target(targets::creature_of_subtype::<{ lands::sub(Subtype::Ninja) }>)]),
    ],
    ..oracle::HIGURE_THE_STILL_WIND
};
