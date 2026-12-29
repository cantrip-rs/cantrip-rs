use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens};
use cantrip_oracle as oracle;

/// "Untapped creatures you control with flying": the part that taps them asks for untapped ones you control.
fn creature_with_flying(q: &dyn Query, _: &Asker, id: ObjectId) -> bool {
    targets::has_flying_creature(q, id)
}

/// "You may cast this spell as though it had flash by tapping three untapped creatures you control with flying in addition to
/// paying its other costs." (CR 601.2b, 601.2h, 118.8, 702.8): an optional additional cost that buys flash. The creatures'
/// {T} is not what is paid, so summoning-sick ones may be tapped (CR 302.6).
const FLASH: OptionalCost = OptionalCost { flash: true, ..OptionalCost::new(Cost::tap_untapped(3, creature_with_flying)) };

/// "Destroy all creatures. Create three 1/1 black Faerie Rogue creature tokens with flying." (CR 701.8a, 111.1).
fn scour(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::destroy_all_creatures(g, item)?;
    g.end_sentence();
    tokens::create_faerie_rogues::<3>(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], scour),
    optional_cost: Some(FLASH),
    labels: &["Cast without flash", "Flash: Tap three creatures with flying"],
    ..oracle::TEGWYLLS_SCOURING
};

pub static EXTRA: &[&CardDef] = &[&tokens::FAERIE_ROGUE];
