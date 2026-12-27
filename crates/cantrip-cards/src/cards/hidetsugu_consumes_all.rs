use cantrip_api::*;
use cantrip_mechanics::{effects, exile_this_then_return_it_transformed, triggers};
use cantrip_oracle as oracle;

fn destroy_the_cheap(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    effects::destroy_nonland_permanents_with_mana_value_at_most(g, 1);
    Ok(())
}

fn exile_all_graveyards(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    effects::exile_all_graveyards(g);
    Ok(())
}

/// "Whenever this creature deals damage to a player, if it has dealt 10 or more damage to that player this turn" (CR 603.4): all the
/// damage this object dealt that player this turn, in combat or not, and the damage that sets it off, which is not in the history while
/// its triggers are looked for (`Game::history_end`). A Vessel that left and came back is a new object, whose earlier damage was
/// another's (CR 400.7).
fn hits_a_player_it_has_dealt_ten_or_more(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    let Event::Damage { amount, .. } = event else { return None };
    triggers::this_deals_damage_to_a_player(q, source, event).filter(|fired| {
        let earlier: u32 = q.history().damage_dealt().filter(|d| d.source == source && d.target == fired.subject).map(|d| d.amount).sum();
        earlier + *amount as u32 >= 10
    })
}

pub static BACK: CardDef = CardDef {
    abilities: &[
        triggered(
            when(EventMask::DAMAGE, triggers::this_deals_damage),
            effects::plus_one_counter_on_this,
            "Whenever this creature deals damage, put a +1/+1 counter on it.",
        )
        .sums_per_subject(),
        // The damage dealt this turn never shrinks, so what was true as it triggered is true as it resolves (CR 603.4).
        triggered(
            when(EventMask::DAMAGE, hits_a_player_it_has_dealt_ten_or_more),
            effects::that_player_loses_the_game,
            "Whenever this creature deals damage to a player, if it has dealt 10 or more damage to that player this turn, they lose the game.",
        ),
    ],
    ..oracle::VESSEL_OF_THE_ALL_CONSUMING
};

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(1, destroy_the_cheap, "I \u{2014} Destroy each nonland permanent with mana value 1 or less."),
        chapter(2, exile_all_graveyards, "II \u{2014} Exile all graveyards."),
        chapter(3, exile_this_then_return_it_transformed, "III \u{2014} Exile this Saga, then return it to the battlefield transformed under your control."),
    ],
    back: Some(&BACK),
    ..oracle::HIDETSUGU_CONSUMES_ALL
};
