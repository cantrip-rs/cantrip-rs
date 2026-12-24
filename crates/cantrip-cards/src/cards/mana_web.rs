use cantrip_api::*;
use cantrip_mechanics::mana;
use cantrip_oracle as oracle;

/// "Whenever a land an opponent controls is tapped for mana" (CR 106.12a): the land, its controller - the one player who can activate
/// its abilities (CR 602.2) - for "that player", and the types it produced. Not a mana ability (CR 605.1b), so it uses the stack.
fn an_opponents_land_is_tapped_for_mana(q: &dyn Query, asker: &Asker, event: &Event) -> Option<Fired> {
    let (land, player, produced) = mana::land_tapped_for_mana(q, event)?;
    if player == asker.controller {
        return None;
    }
    mana::that_land_produced(land, player, produced)
}

/// "Tap all lands that player controls that could produce any type of mana that land could produce" (CR 106.7, 701.26a): every type
/// any mana ability of that land could make as this resolves, colorless included, not only what it was tapped for (the ruling).
/// A land that has left by then is judged as it last existed, with what it did produce (CR 608.2h).
fn tap_that_players_lands_sharing_a_mana_type(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(land) = item.subject else { return Ok(()) };
    let types = types_it_could_produce(g, land) | if is_live(g, land) { 0 } else { item.data[1] };
    let mut lands = g.permanents_of(PlayerId(item.data[0] as u8));
    lands.retain(|&id| g.chars(id).is(CardType::Land) && types_it_could_produce(g, id) & types != 0);
    g.tap_together(&lands);
    Ok(())
}

/// The types of mana `permanent` could produce (CR 106.1b, 106.7), a bit for each `Mana` as `mana::that_land_produced` writes them.
fn types_it_could_produce(q: &dyn Query, permanent: ObjectId) -> u32 {
    let (colors, colorless) = q.producible_types(permanent);
    let could = |mana: Mana| mana.color().map_or(colorless, |color| colors.has(color));
    Mana::ALL.into_iter().filter(|&mana| could(mana)).fold(0, |types, mana| types | 1 << mana as u32)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::TAPPED_FOR_MANA, an_opponents_land_is_tapped_for_mana),
        tap_that_players_lands_sharing_a_mana_type,
        "Whenever a land an opponent controls is tapped for mana, tap all lands that player controls that could produce any type of mana that land could produce.",
    )],
    ..oracle::MANA_WEB
};
