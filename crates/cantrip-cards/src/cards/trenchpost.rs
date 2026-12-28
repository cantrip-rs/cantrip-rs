use cantrip_api::*;
use cantrip_mechanics::{permanents_with_subtype_you_control, targets};
use cantrip_oracle as oracle;

/// "{3}, {T}: Target player mills a card for each Locus you control." (CR 701.17a, 115.1): every Locus its controller controls as it
/// resolves (CR 608.2h), Trenchpost itself among them while it is one.
fn target_player_mills_a_card_for_each_locus_you_control(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let locus = g.words(item.object).subtype(Subtype::Locus);
    let loci = permanents_with_subtype_you_control(g, item.controller, locus);
    g.mill(player, loci as u32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(cost("{3}").and(TAP), target_player_mills_a_card_for_each_locus_you_control,
            "{3}, {T}: Target player mills a card for each Locus you control.").targets(&[targets::PLAYER]),
    ],
    ..oracle::TRENCHPOST
};
