use cantrip_api::*;
use cantrip_mechanics::replacements::{become_tokens, creature_tokens_under_your_control};
use cantrip_mechanics::tokens::ANGEL;
use cantrip_oracle as oracle;

/// "... that many 4/4 white Angel creature tokens with flying and vigilance are created instead" (CR 614.1a, 111.1): the same count, still
/// tapped, attacking or whatever else the effect creating them says of its tokens (the ruling).
fn angels_instead(q: &dyn Query, me: &Asker, proposal: &mut Proposal) {
    if let Proposal::TokenCreation(t) = proposal {
        become_tokens(q, me, t, &ANGEL);
    }
}

pub static CARD: CardDef = CardDef {
    replacements: &[replacement(
        ReplacementKind::TokenCreation,
        creature_tokens_under_your_control,
        angels_instead,
        "creates 4/4 white Angel creature tokens with flying and vigilance instead",
    )],
    ..oracle::DIVINE_VISITATION
};

pub static EXTRA: &[&CardDef] = &[&ANGEL];
