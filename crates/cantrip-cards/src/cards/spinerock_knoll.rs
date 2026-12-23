use cantrip_api::*;
use cantrip_mechanics::hideaway;
use cantrip_mechanics::hideaway_play::play_exiled_card;
use cantrip_mechanics::mana;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

/// "Hideaway 4" (CR 702.75a): the shared hideaway-four look, exile and bottoming as this land enters.
fn hide_a_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    hideaway(g, item, 4)
}

/// "An opponent was dealt 7 or more damage this turn" (CR 120.2): the damage one opponent of `you` was dealt this turn by all
/// sources together, counted as the ability resolves.
fn an_opponent_was_dealt_seven_or_more_this_turn(q: &dyn Query, you: PlayerId) -> bool {
    q.state().opponents_ever(you).any(|opponent| {
        let dealt: u32 = q.history().damage_dealt().filter(|d| d.target == Target::Player(opponent)).map(|d| d.amount).sum();
        dealt >= 7
    })
}

/// "You may play the exiled card without paying its mana cost if an opponent was dealt 7 or more damage this turn" (CR 118.9,
/// 608.2g): the condition is checked once as the ability resolves; if it is not met, nothing is played.
fn play_the_exiled_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let q: &dyn Query = g;
    if !an_opponent_was_dealt_seven_or_more_this_turn(q, item.controller) {
        return Ok(());
    }
    play_exiled_card(g, item, item.controller)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::R), "{T}: Add {R}."),
        triggered(
            THIS_ENTERS,
            hide_a_card,
            "Hideaway 4 (When this land enters, look at the top four cards of your library, exile one face down, then put the rest on the bottom in a random order.)",
        ),
        ability(
            cost("{R}, {T}"),
            play_the_exiled_card,
            "{R}, {T}: You may play the exiled card without paying its mana cost if an opponent was dealt 7 or more damage this turn.",
        ),
    ],
    enters: Some(mana::enters_tapped),
    ..oracle::SPINEROCK_KNOLL
};
