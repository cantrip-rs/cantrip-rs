use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "An untapped legendary permanent you control" as the permanent a cost taps (CR 118.3, 205.4a): legendary as the layers made it,
/// and one that came under its controller's control this turn counts (CR 302.6).
fn untapped_legendary_permanent_you_control(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    q.controller(id) == asker.controller && !q.obj(id).tapped && q.chars(id).supertypes.legendary
}

/// "{T}: Add {C}." "Tap an untapped legendary permanent you control: Untap this artifact."
pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(Cost::tap_untapped(1, untapped_legendary_permanent_you_control), effects::untap_self, "Tap an untapped legendary permanent you control: Untap this artifact."),
    ],
    ..oracle::HONOR_WORN_SHAKU
};
