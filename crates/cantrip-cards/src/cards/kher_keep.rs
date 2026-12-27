use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

fn make_kobold(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::KOBOLDS_OF_KHER_KEEP, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(cost("{1}{R}, {T}"), make_kobold, "{1}{R}, {T}: Create a 0/1 red Kobold creature token named Kobolds of Kher Keep."),
    ],
    ..oracle::KHER_KEEP
};

pub static EXTRA: &[&CardDef] = &[&tokens::KOBOLDS_OF_KHER_KEEP];
