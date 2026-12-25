use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// A Vibranium artifact token: "They're artifacts with indestructible and '{T}: Add {C}. This mana can't be spent to cast a
/// nonartifact spell.'" (the mana restriction is as Powerstone's, CR 106.6, 111.10w).
static VIBRANIUM: CardDef = CardDef {
    types: TypeSet::of(&[CardType::Artifact]),
    keywords: Keywords::of(&[Keyword::Indestructible]),
    abilities: &[mana_ability(TAP, add_n(Mana::C, 1).only_for(ManaRestriction::NotNonartifactSpells), "{T}: Add {C}. This mana can't be spent to cast a nonartifact spell.")],
    text: "Indestructible\n{T}: Add {C}. This mana can't be spent to cast a nonartifact spell.",
    ..token!(Vibranium)
};

/// "When this artifact enters, create two tapped Vibranium tokens." They are predefined tokens (CR 111.10w).
fn create_two_tapped_vibranium(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_by_rule(g, item.controller, &VIBRANIUM, 2, true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, create_two_tapped_vibranium, "When this artifact enters, create two tapped Vibranium tokens."),
        ability(
            cost("{6}, {T}"),
            effects::return_first_target_to_battlefield_with_counters::<{ CounterKind::Finality as usize }, 1>,
            "{6}, {T}: Return target artifact card from your graveyard to the battlefield with a finality counter on it. Activate only as a sorcery.",
        )
            .targets(&[targets::ARTIFACT_CARD_IN_YOUR_GRAVEYARD])
            .sorcery_speed(),
    ],
    ..oracle::SHURIS_FABRICATOR
};

pub static EXTRA: &[&CardDef] = &[&VIBRANIUM];
