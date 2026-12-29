use cantrip_api::*;
use cantrip_mechanics::{choose, library, statics, triggers};
use cantrip_oracle as oracle;

/// "Exile a card at random from each opponent's graveyard. You may cast any number of spells from among cards exiled this way
/// without paying their mana costs. Then each player who owns a spell you cast this way loses life equal to its mana value."
/// (CR 608.2c, 608.2g, 118.9, 119.3): one card from each opponent's graveyard, exiled together; the spells are cast while this
/// resolves; then each owner loses, at once, the total mana value of their spells that were cast (read from the history, the
/// casts of these cards made since, with the spells still on the stack).
fn kefka(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let opponents: Vec<PlayerId> = g.state().opponents(item.controller).collect();
    let mut picked = Vec::new();
    for opponent in opponents {
        let graveyard: Vec<ObjectId> = g.state().graveyard_cards(opponent).into_iter().collect();
        picked.extend(library::random_of(g, &graveyard));
    }
    let exiled: Vec<ObjectId> = g.exile_all(&picked).into_iter().filter(|&card| g.obj(card).zone.is(ZoneKind::Exile)).collect();
    g.end_sentence();
    let before = g.history().all().len();
    choose::cast_any_number_free(g, item.controller, item.object, &exiled)?;
    g.end_sentence();
    let cast: Vec<ObjectId> = g.history().all()[before..]
        .iter()
        .filter_map(|r| match r.event {
            Event::Cast(c) if exiled.iter().any(|&card| g.obj(card).became == Some(c.spell)) => Some(c.spell),
            _ => None,
        })
        .collect();
    let losses: Vec<(PlayerId, i32)> = cast.iter().map(|&spell| (g.obj(spell).owner, g.mana_value(spell) as i32)).collect();
    g.lose_life_together(&losses);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_END_STEP,
        kefka,
        "At the beginning of your end step, exile a card at random from each opponent's graveyard. You may cast any number of spells from among cards exiled this way without paying their mana costs. Then each player who owns a spell you cast this way loses life equal to its mana value.",
    )],
    statics: &[static_ability(Layer::Ability, statics::itself_during_your_turn, statics::have_indestructible, "During your turn, Kefka has indestructible.")],
    ..oracle::KEFKA_DANCING_MAD
};
