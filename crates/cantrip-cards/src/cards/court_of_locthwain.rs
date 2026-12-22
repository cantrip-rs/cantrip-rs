use cantrip_api::*;
use cantrip_mechanics::{effects, targets, top_of_library, triggers};
use cantrip_oracle as oracle;

/// "Exile the top card of target opponent's library. You may play that card for as long as it remains exiled, and mana of any type
/// can be spent to cast it. If you're the monarch, until end of turn, you may cast a spell from among cards exiled with this
/// enchantment without paying its mana cost." (CR 406.6, 607.2a, 609.4b, 118.9): the monarch is read as this resolves, and the one
/// free spell may be any card this enchantment has exiled, on this turn or before.
fn exile_the_top_card_and_may_cast_one_free_as_the_monarch(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let with_this = g.linked(item);
    if g.target_legal(item, 0)
        && let Some(opponent) = item.target(0).player()
    {
        let top = top_of_library(g, opponent, 1);
        for card in g.exile_with(&top, with_this, false) {
            g.allow_play(card, you, PlayGrant { lands: true, any_type: true, ..PlayGrant::CAST });
        }
    }
    if g.state().player(you).monarch {
        let free = PlayGrant { instead: Some(ManaCost::ZERO), expiry: Expiry::EndOfTurn, ..PlayGrant::CAST };
        g.allow_play_exiled_with(with_this, you, free, true);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, effects::become_monarch, "When this enchantment enters, you become the monarch."),
        triggered(
            triggers::YOUR_UPKEEP,
            exile_the_top_card_and_may_cast_one_free_as_the_monarch,
            "At the beginning of your upkeep, exile the top card of target opponent's library. You may play that card for as long as it remains exiled, and mana of any type can be spent to cast it. If you're the monarch, until end of turn, you may cast a spell from among cards exiled with this enchantment without paying its mana cost.",
        )
        .targets(&[targets::OPPONENT]),
    ],
    ..oracle::COURT_OF_LOCTHWAIN
};
