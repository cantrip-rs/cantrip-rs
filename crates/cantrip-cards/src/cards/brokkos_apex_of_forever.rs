use cantrip_api::*;
use cantrip_mechanics::mutate;
use cantrip_oracle as oracle;

const MUTATE_COST: ManaCost = mana("{2}{U/B}{G}{G}");

/// "You may cast this card from your graveyard using its mutate ability" (CR 702.140a, 601.3): the same mutate cost, paid for the card
/// in its owner's graveyard and only there; its mana cost opens nothing from there.
const FROM_THE_GRAVEYARD: WayDef =
    way(Cost::mana(MUTATE_COST), ZoneKind::Graveyard, "Mutate {2}{U/B}{G}{G} (from your graveyard)").kind(WayKind::Mutate).only_from();

pub static CARD: CardDef = CardDef {
    ways: &[mutate::way(MUTATE_COST, "Mutate {2}{U/B}{G}{G}"), FROM_THE_GRAVEYARD],
    ..oracle::BROKKOS_APEX_OF_FOREVER
};
