use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Exile all graveyards."
fn exile_graveyards(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    effects::exile_all_graveyards(g);
    Ok(())
}

/// "Each opponent loses all counters." (CR 122.1, 101.4): every kind a player can have, all of each; yours stay.
fn opponents_lose_all_counters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    for player in g.state().opponents(item.controller).collect::<Vec<_>>() {
        for kind in PlayerCounter::ALL {
            let has = kind.on(g.state().player(player));
            g.remove_player_counters(player, kind, has);
        }
    }
    Ok(())
}

/// "Choose one or more" (CR 700.2): the chosen modes are performed in the order written (CR 700.2a).
static MODAL: ModalDef = modes(&[
    mode(effects::destroy_all_creatures, "Destroy all creatures."),
    mode(effects::destroy_all_of_type::<{ CardType::Planeswalker as u8 }>, "Destroy all planeswalkers."),
    mode(effects::destroy_all_of_type::<{ CardType::Battle as u8 }>, "Destroy all battles."),
    mode(exile_graveyards, "Exile all graveyards."),
    mode(opponents_lose_all_counters, "Each opponent loses all counters."),
])
.choose(1, 5);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::FINAL_ACT };
