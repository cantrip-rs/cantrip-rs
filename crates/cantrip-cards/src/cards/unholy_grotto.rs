use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target Zombie card from your graveyard" (CR 115.1, 205.3m): any card type, the word read through this land's text (CR 612.2).
fn zombie_card_in_your_graveyard(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::subtype_card_in_your_graveyard(q, asker, t, &[Subtype::Zombie])
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(cost("{B}, {T}"), effects::put_first_target_on_top_of_library, "{B}, {T}: Put target Zombie card from your graveyard on top of your library.")
            .targets(&[target(zombie_card_in_your_graveyard)]),
    ],
    ..oracle::UNHOLY_GROTTO
};
