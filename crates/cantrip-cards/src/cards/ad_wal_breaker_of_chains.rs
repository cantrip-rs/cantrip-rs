use cantrip_api::select::{Choice, SelectFn, Verdict};
use cantrip_api::*;
use cantrip_mechanics::library::reveal_top_select_to_hand_rest_to_bottom_in_random_order;
use cantrip_mechanics::select::{self, part};
use cantrip_mechanics::triggers::{self, THIS_ENTERS};
use cantrip_mechanics::{effects, lands};
use cantrip_oracle as oracle;

/// "An Assassin, Pirate, or Vehicle card" (CR 205.3), each subtype read through the words of this card's text (CR 612).
fn assassin_pirate_or_vehicle(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    let words = q.words(choice.source);
    let subtypes = [words.subtype(Subtype::Assassin), words.subtype(Subtype::Pirate), words.subtype(Subtype::Vehicle)];
    Verdict::each(choice, |card| subtypes.iter().any(|&s| q.chars(card).has_subtype(s)))
}

/// "Reveal the top six cards of your library. Put an Assassin, Pirate, or Vehicle card from among them into your hand and the
/// rest on the bottom of your library in a random order." (CR 701.20a): one, and it is not optional where there is one.
fn reveal_six(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let rule = select::cards(select::exactly(1))
        .with(part(&(assassin_pirate_or_vehicle as SelectFn), 0, ""))
        .called("Assassin, Pirate, or Vehicle");
    reveal_top_select_to_hand_rest_to_bottom_in_random_order(g, item.controller, item.object, 6, rule)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ENTERS,
            reveal_six,
            "When Adéwalé enters, reveal the top six cards of your library. Put an Assassin, Pirate, or Vehicle card from among them into your hand and the rest on the bottom of your library in a random order.",
        ),
        triggered(
            when_asked(EventMask::DAMAGE, triggers::subtype_you_control_deal_combat_damage_to_player::<{ lands::sub(Subtype::Vehicle) }>),
            effects::may_return_this_card_to_hand,
            "Whenever a Vehicle you control deals combat damage to a player, you may return this card from your graveyard to your hand.",
        )
        // It returns this card from the graveyard, so it functions only there (CR 113.6m).
        .functions_in(IN_A_GRAVEYARD),
    ],
    ..oracle::AD_WAL_BREAKER_OF_CHAINS
};
