use cantrip_api::*;
use cantrip_mechanics::{artifacts_you_control, card_types, effects, mana, tokens, triggers};
use cantrip_oracle as oracle;

/// "If you control five or more artifacts" (CR 603.4): checked as your end step begins and again as the ability resolves.
fn you_control_five_or_more_artifacts(q: &dyn Query, me: &Asker) -> bool {
    artifacts_you_control(q, me.controller) >= 5
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        // One trigger for each player damaged, however many creatures dealt it (CR 603.2c).
        triggered(
            when_asked(EventMask::DAMAGE, triggers::creature_you_control_deals_combat_damage_to_player),
            tokens::create_a_treasure,
            "Whenever one or more creatures you control deal combat damage to a player, create a Treasure token.",
        )
        .sums_per_subject(),
        triggered(
            triggers::YOUR_END_STEP,
            effects::transform_self,
            "At the beginning of your end step, if you control five or more artifacts, transform Storm the Vault.",
        )
        .condition(you_control_five_or_more_artifacts),
    ],
    back: Some(&BACK),
    ..oracle::STORM_THE_VAULT
};

pub static BACK: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add_any_color(1), "{T}: Add one mana of any color."),
        // Counted as the ability resolves; Vault of Catlacan itself is a land and no artifact.
        mana_ability(
            TAP,
            add_by(mana::add_for_each_of_type::<{ Mana::U as u8 }, { card_types(&[CardType::Artifact]) }>),
            "{T}: Add {U} for each artifact you control.",
        ),
    ],
    ..oracle::VAULT_OF_CATLACAN
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
