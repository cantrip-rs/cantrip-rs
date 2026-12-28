use cantrip_api::*;
use cantrip_mechanics::lands;
use cantrip_oracle as oracle;

/// "Spend this mana only to cast an Elemental spell or activate an ability of an Elemental." (CR 106.6, 109.2): an Elemental
/// spell of any card type (a kindred one too), or an ability of an Elemental permanent - not of an Elemental card in a hand or
/// graveyard (the 2008-04-01 ruling). Any part of the spell's total cost, alternative and additional costs too.
pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        mana_ability(
            TAP,
            add_any_color(1).only_for(ManaRestriction::Subtypes(SubtypeSpells::of(Subtype::Elemental).or_abilities_of_permanents())),
            "{T}: Add one mana of any color. Spend this mana only to cast an Elemental spell or activate an ability of an Elemental.",
        ),
    ],
    enters: Some(lands::enters_tapped_unless_you_reveal::<{ lands::sub(Subtype::Elemental) }, { lands::sub(Subtype::Elemental) }>),
    ..oracle::PRIMAL_BEYOND
};
