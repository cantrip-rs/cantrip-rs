use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{effects, land_until_cast, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, effects::first_target_cant_attack_or_block_until_your_next_turn, "When this creature enters, target creature an opponent controls can't attack or block until your next turn.")
            .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS]),
        land_until_cast::ability::<0>(
            cost("{2}"),
            "{2}, Exile this card from your hand: Target land gains \"{T}: Add {G}, {W}, or {U}\" until this card is cast from exile. You may cast this card for as long as it remains exiled.",
        ),
    ],
    delayed: &[mana_ability(TAP, add_one_of(&[Color::Green, Color::White, Color::Blue]), "{T}: Add {G}, {W}, or {U}.")],
    ..oracle::SPARAS_ADJUDICATORS
};
