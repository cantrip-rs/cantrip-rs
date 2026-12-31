use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets, tokens, untapped_subtype_you_control};
use cantrip_oracle as oracle;

/// "Tap X untapped Knights you control", not counting the source: Aryel is tapped by the ability's own {T}, so it can't be
/// one of the X (CR 118.3, 602.2b). Without this the count taken at announcement would include Aryel and offer X one too high.
fn other_untapped_knight_you_control(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    id != asker.source && untapped_subtype_you_control::<{ lands::sub(Subtype::Knight) }>(q, asker, id)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "{2}{W}, {T}: Create a 2/2 white Knight creature token with vigilance." (CR 111.1, 602.2)
        ability(
            cost("{2}{W}").and(TAP),
            tokens::create_a_knight,
            "{2}{W}, {T}: Create a 2/2 white Knight creature token with vigilance.",
        ),
        // "{B}, {T}, Tap X untapped Knights you control: Destroy target creature with power X or less." (CR 107.3a, 118.3, 601.2b-c):
        // X is announced and paid for by tapping X other untapped Knights (Aryel itself is already tapped by its {T}), then the
        // target is chosen with X in hand (`targets_after_x`), and the destroy resolves only if its power is still X or less (CR 608.2b).
        ability(
            cost("{B}, {T}").and(tap_x_untapped(other_untapped_knight_you_control)),
            effects::destroy_first_target,
            "{B}, {T}, Tap X untapped Knights you control: Destroy target creature with power X or less.",
        )
        .targets(&[targets::CREATURE_WITH_POWER_X_OR_LESS])
        .targets_after_x(),
    ],
    ..oracle::ARYEL_KNIGHT_OF_WINDGRACE
};

pub static EXTRA: &[&CardDef] = &[&tokens::KNIGHT];
