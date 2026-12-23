use cantrip_api::*;
use cantrip_mechanics::{library, select, triggers};
use cantrip_oracle as oracle;

fn instant_sorcery_or_battle(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    Verdict::each(choice, |card| {
        let chars = q.chars(card);
        chars.is(CardType::Instant) || chars.is(CardType::Sorcery) || chars.is(CardType::Battle)
    })
}

/// "You may put an instant, sorcery, or battle card": one at most, and choosing none is not doing it (CR 608.2d).
const INSTANT_SORCERY_OR_BATTLE_CARD: select::Selection =
    select::Selection::of(select::up_to(1), &[select::part(&(instant_sorcery_or_battle as SelectFn), 0, "")]).called("instant, sorcery, or battle");

/// "Each player mills two cards. Then you may put an instant, sorcery, or battle card from your graveyard on top of your library"
/// (CR 701.17a, 608.2c): every player mills at once, and the card is chosen from your graveyard as the mill left it.
fn each_player_mills_two_then_you_may_put_a_card_on_top(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::each_player_mills(g, 2);
    library::put_a_card_from_your_graveyard_on_top(g, item, INSTANT_SORCERY_OR_BATTLE_CARD)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        each_player_mills_two_then_you_may_put_a_card_on_top,
        "When this creature enters, each player mills two cards. Then you may put an instant, sorcery, or battle card from your graveyard on top of your library.",
    )],
    ..oracle::HALO_CHARGED_SKAAB
};
