use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Exile all creatures. For each card exiled this way, you may play that card for as long as it remains exiled, and mana of any
/// type can be spent to cast that spell. Exile Heartless Conscription." All creatures leave together. A token ceases to exist in
/// exile (CR 111.7), and the permission is for the new object in exile alone (CR 400.7), so a commander put into the command zone is
/// not under it. To play a card is to cast it or to play it as a land (CR 701.18b), so a creature that is a land may be played too.
fn exile_all_creatures_and_allow_play(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures = effects::creatures_on_the_battlefield(g);
    let exiled = g.exile_all(&creatures);
    g.end_sentence();
    for card in exiled {
        g.allow_play(card, item.controller, PlayGrant { lands: true, any_type: true, ..PlayGrant::CAST });
    }
    g.end_sentence();
    g.exile(item.object);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], exile_all_creatures_and_allow_play),
    ..oracle::HEARTLESS_CONSCRIPTION
};
