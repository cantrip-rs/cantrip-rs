//! What mana may pay which symbol of a cost (CR 106.6, 107.4, 609.4b): one relation, `pays`, which the search of what could be
//! paid, the pool's options, the check of an answer and the payment all take. A payment builds its `Spending` once from what it
//! is for and the "as though" permissions it has; each reader asks the relation of the units it holds.

use cantrip_api::*;
use cantrip_state::ManaPart;

use crate::static_rules::{AS_ITSELF, AsThough, SNOW};

/// A symbol of a cost as one unit of mana pays it (CR 107.4): a colored symbol or {C}, one mana of that type (CR 107.4b-c); a
/// hybrid symbol, one of either type (CR 107.4e); X's part where only some mana may pay it ("Spend only black mana on X", CR
/// 107.3, 601.2h); the rest of the generic mana, any mana (CR 107.4b) but what can't pay generic costs (`GENERIC`); a symbol any mana
/// pays as though it were of its color or type (CR 609.4b, `ManaCost::as_generic`); {S}, one mana from a snow source (CR 107.4h), a generic
/// symbol too. A Phyrexian
/// or monocolored hybrid symbol is announced before any mana pays it (CR 601.2b), and is then one of these.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Symbol {
    Type(Mana),
    Hybrid(Mana, Mana),
    X(XMana),
    Generic,
    Any,
    Snow,
}

/// The mark on what a symbol asks for (`Symbol::types`) that says it is generic mana, X's included (CR 107.4b), or {S} ("a generic
/// mana symbol", its ruling of 2021-02-05, though no reduction of generic mana reaches it, CR 107.4h): mana that can't be spent to pay
/// generic costs doesn't pay it (CR 106.6, `ManaRestriction::pays_generic`). No mana is of it.
pub(crate) const GENERIC: u8 = 1 << 7;

impl Symbol {
    /// The types of mana that pay it, a bit for each `Mana` (W U B R G C), with `GENERIC` where it is a generic symbol.
    pub(crate) const fn types(self) -> u8 {
        match self {
            Symbol::Type(m) => 1 << m as u8,
            Symbol::Hybrid(a, b) => 1 << a as u8 | 1 << b as u8,
            Symbol::X(x) => x.types | GENERIC,
            Symbol::Generic | Symbol::Snow => 0b11_1111 | GENERIC,
            Symbol::Any => 0b11_1111,
        }
    }

    /// Whether only mana from a snow source pays it.
    pub(crate) const fn snow(self) -> bool {
        matches!(self, Symbol::Snow)
    }
}

/// The symbols mana pays of what is still owed, `owed`, each with how many: one for each type (W U B R G C), one for each kind
/// of hybrid symbol (`Hybrids::kinds`), X's part where only some mana may pay it, the rest of the generic mana, the symbols any mana
/// pays, and {S}.
pub(crate) fn owed_symbols(owed: &ManaCost) -> impl Iterator<Item = (Symbol, u32)> + '_ {
    Mana::ALL
        .into_iter()
        .map(|m| (Symbol::Type(m), owed.symbols[m as usize]))
        .chain(owed.hybrid.kinds().map(|((a, b), n)| (Symbol::Hybrid(a, b), n)))
        .chain([(Symbol::X(owed.x_mana), owed.x_part()), (Symbol::Generic, owed.plain_generic() - owed.any_symbols().min(owed.plain_generic())), (Symbol::Any, owed.any_symbols()), (Symbol::Snow, owed.snow)])
        .filter(|&(_, n)| n > 0)
}

/// Mana of one kind in a pool, as a payment spends it (CR 106.3, 106.6, 107.4h): its type, whether a snow source made it, its
/// restriction, and the source a rule tells it apart by (`static_rules::mana_told_apart`), with how many units there are.
#[derive(Clone, Copy)]
pub(crate) struct ManaGroup {
    pub(crate) mana: Mana,
    pub(crate) snow: bool,
    pub(crate) restriction: Option<ManaRestriction>,
    pub(crate) from: Option<ManaPart>,
    pub(crate) n: u32,
}

impl ManaGroup {
    /// What is left of its restriction once that is judged (`Spending::admits`): only that it can't pay generic costs (CR 106.6),
    /// which every symbol asks it.
    pub(crate) fn judged(&self) -> Option<ManaRestriction> {
        self.restriction.filter(|r| !r.pays_generic()).map(|_| ManaRestriction::NotGeneric)
    }
}

/// How a payment may spend mana, built once for it (and again where what it reads may have changed, CR 611.3a): what it is for,
/// which restricted mana must allow (CR 106.6), and what mana may be spent as though it were - of any color or any type for the
/// whole cost (`AnyMana`: Mycosynth Lattice, a permission to cast a spell), or of one type as another for every payment
/// (`as_though`: Sunglasses of Urza's white as though red; mana from a snow source, Draugr Necromancer), CR 609.4b.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Spending {
    /// What the mana pays for (CR 106.6): `None` where no restricted mana is judged - the player has none, or the question is of
    /// unrestricted mana alone.
    payment: Option<ManaPayment>,
    any: AnyMana,
    /// For each type, the other types a unit of it may be spent as though it were, and those a unit from a snow source may.
    as_though: AsThough,
    /// Whether some unit pays a symbol of a type not its own (`any` or `as_though`): only then is a unit's type widened.
    wide: bool,
    /// Whether some mana of the payer's can't pay generic costs (`ManaRestriction::pays_generic`), so that which unit pays which symbol
    /// matters beyond its type.
    apart: bool,
    /// What the source of every unit was, one of these kinds, as it produced it (CR 106.3): "spend only mana produced by creatures to
    /// cast this spell" (`CardDef::mana_only_from`). None for a payment any source's mana may be spent on.
    from: SourceKinds,
}

impl Spending {
    /// Unrestricted mana, each unit as its own type.
    pub(crate) const PLAIN: Spending = Spending { payment: None, any: AnyMana::No, as_though: AS_ITSELF, wide: false, apart: false, from: SourceKinds::NONE };

    pub(crate) fn new(payment: Option<ManaPayment>, any: AnyMana, as_though: AsThough) -> Spending {
        Spending { payment, any, as_though, wide: any != AnyMana::No || as_though != AS_ITSELF, apart: false, from: SourceKinds::NONE }
    }

    /// The same, `apart` whether some of the payer's mana can't pay generic costs.
    pub(crate) fn telling_apart(self, apart: bool) -> Spending {
        Spending { apart, ..self }
    }

    /// The same, only mana whose source was one of `kinds` spent, any for none.
    pub(crate) fn only_from(self, kinds: SourceKinds) -> Spending {
        Spending { from: kinds, ..self }
    }

    /// Whether only mana of some sources may be spent (`only_from`): the pool is then read by its sources.
    pub(crate) fn by_source(&self) -> bool {
        !self.from.is_empty()
    }

    /// Whether mana whose source was `kinds` as it produced it may be spent (CR 106.3, `ManaFrom::kinds`).
    #[inline]
    pub(crate) fn admits_source(&self, kinds: SourceKinds) -> bool {
        self.from.is_empty() || !kinds.among(self.from).is_empty()
    }

    /// Whether some mana of the payer's can't pay generic costs (CR 106.6, `ManaRestriction::pays_generic`).
    pub(crate) fn tells_apart(&self) -> bool {
        self.apart
    }

    /// Whether the pool is matched to a cost as a flow from its groups to the symbols, a count of each type not telling what may pay
    /// what: some type may be spent as though it were another (`spends_as_though`), some mana can't pay generic costs, or only some
    /// sources' mana may be spent.
    pub(crate) fn by_flow(&self) -> bool {
        self.apart || self.by_source() || self.spends_as_though()
    }

    /// For `payment`, each unit as its own type.
    pub(crate) fn of(payment: Option<ManaPayment>) -> Spending {
        Spending { payment, ..Spending::PLAIN }
    }

    /// For unrestricted mana alone, a type spent as though it were another as `as_though` says.
    pub(crate) fn as_though(as_though: AsThough) -> Spending {
        Spending::new(None, AnyMana::No, as_though)
    }

    /// What mana may be spent as for the whole cost (`AnyMana`).
    pub(crate) fn any(&self) -> AnyMana {
        self.any
    }

    /// What each type, and mana from a snow source, may be spent as though it were (`AsThough`).
    pub(crate) fn as_though_of(&self) -> &AsThough {
        &self.as_though
    }

    /// The other types the payer may choose to spend a unit of `unit` as though it were (`ActionOption::spend_as`).
    pub(crate) fn as_others(&self, unit: &ManaGroup) -> u8 {
        let types = self.as_though[unit.mana as usize] | if unit.snow { self.as_though[SNOW] } else { 0 };
        types & !(1 << unit.mana as u8)
    }

    /// Whether what a unit may be spent as depends on whether its source is snow.
    pub(crate) fn reads_snow(&self) -> bool {
        self.as_though[SNOW] != 0
    }

    /// Whether some type may be spent as though it were another, unit by unit (`as_though`): such mana is matched as a flow.
    pub(crate) fn spends_as_though(&self) -> bool {
        self.as_though != AS_ITSELF
    }

    /// The same, a unit spent as itself: no type spent as though it were another, though mana of any color or type still is
    /// (that is how the whole cost is paid, never a choice for a unit).
    pub(crate) fn as_itself(&self) -> Spending {
        Spending::new(self.payment, self.any, AS_ITSELF).telling_apart(self.apart).only_from(self.from)
    }

    /// What matches the mana to what is left of a cost once it is viewed as such a payment asks for it (`view`): every symbol
    /// mana of any color or type pays is generic there, so what is left is matched by each unit's own type and what it may be
    /// spent as though it were.
    pub(crate) fn viewed(&self) -> Spending {
        Spending::new(self.payment, AnyMana::No, self.as_though).telling_apart(self.apart).only_from(self.from)
    }

    /// The same, its restriction judged for `payment`.
    pub(crate) fn for_payment(&self, payment: Option<ManaPayment>) -> Spending {
        Spending { payment, ..*self }
    }

    /// Whether mana under `restriction` may be spent on this payment (CR 106.6) - any, for mana limited only in the symbols it pays
    /// (`ManaRestriction::NotGeneric`, `takes`).
    #[inline]
    pub(crate) fn admits(&self, restriction: Option<ManaRestriction>) -> bool {
        restriction.is_none_or(|r| matches!(r, ManaRestriction::NotGeneric) || self.payment.as_ref().is_some_and(|p| r.may_pay(p)))
    }

    /// The types of symbol a unit that may be one of `types` (a bit for each `Mana`), from a snow source where `snow`, may pay: its
    /// own, those it may be spent as though it were (`as_though`), and any color or type where the whole cost may be paid so (`any`).
    /// Any higher bit is kept.
    #[inline]
    pub(crate) fn types(&self, types: u8, snow: bool) -> u8 {
        if self.wide { self.widened(types, snow) } else { types }
    }

    #[cold]
    #[inline(never)]
    fn widened(&self, types: u8, snow: bool) -> u8 {
        let by_source = if snow && types & 0b0011_1111 != 0 { self.as_though[SNOW] } else { 0 };
        (0..6).filter(|&m| types & (1 << m) != 0).fold(types | stands_for(self.any) | by_source, |t, m| t | self.as_though[m])
    }

    /// The cost as such a payment asks for it: each symbol any unit pays (mana of any color or type, `AnyMana::view`) is paid as
    /// generic mana. The cost itself is not changed (CR 609.4b).
    pub(crate) fn view(&self, cost: &ManaCost) -> ManaCost {
        self.any.view(cost)
    }
}

/// What a unit spent while mana may be spent as `any` says stands for besides its own type: any color, any type, or nothing more.
pub(crate) const fn stands_for(any: AnyMana) -> u8 {
    match any {
        AnyMana::No => 0,
        AnyMana::Color => 0b0001_1111,
        AnyMana::Type => 0b0011_1111,
    }
}

/// The relation: whether one unit of the mana of `unit` pays `symbol` of a cost paid as `how` spends mana - its restriction lets
/// it be spent on what is paid for and on the symbol (CR 106.6), it comes from a snow source if the symbol is {S} (CR 107.4h), and its type, or a
/// type it may be spent as though it were (CR 609.4b), is one the symbol asks for (CR 107.4).
#[inline]
pub(crate) fn pays(unit: &ManaGroup, symbol: Symbol, how: &Spending) -> bool {
    takes(how, 1 << unit.mana as u8, unit.snow, unit.restriction, symbol.types(), symbol.snow())
}

/// `pays`, for mana that may be any one of `types` - a type yet to be chosen (`Supply`) - and a symbol that takes any one of
/// `asks` (a bit for each `Mana`, with `GENERIC` for generic mana; another is what pays instead of mana, `pay::mana::paid_with`): whether
/// some choice of it pays.
#[inline]
pub(crate) fn takes(how: &Spending, types: u8, snow: bool, restriction: Option<ManaRestriction>, asks: u8, asks_snow: bool) -> bool {
    (!asks_snow || snow) && how.types(types, snow) & asks != 0 && how.admits(restriction) && (asks & GENERIC == 0 || restriction.is_none_or(ManaRestriction::pays_generic))
}

/// Whether `cost` has a symbol mana that can't pay generic costs might pay (CR 106.6, `ManaRestriction::pays_generic`): any but generic
/// mana, {X} and {S}.
pub(crate) fn asks_symbols(cost: &ManaCost) -> bool {
    cost.symbols != [0; 6] || !cost.hybrid.is_empty() || cost.twobrid != [0; 5] || cost.has_phyrexian() || cost.any_symbols() > 0
}

/// Whether a unit of `unit`, spent as itself, pays some symbol of `owed` other than {S}.
pub(crate) fn pays_owed(unit: &ManaGroup, owed: &ManaCost, how: &Spending) -> bool {
    owed_symbols(owed).any(|(symbol, _)| !symbol.snow() && pays(unit, symbol, how))
}

/// Whether a unit of `unit` spent as though it were `spent_as` (CR 609.4b) pays a symbol of `owed` that it does not pay as itself:
/// a symbol of that type, a hybrid one with a half of it and none of its own, X's part where that type may pay it and its own
/// may not. What both pay (generic mana) it pays as itself.
pub(crate) fn pays_only_as(unit: &ManaGroup, owed: &ManaCost, spent_as: Mana) -> bool {
    let itself = ManaGroup { restriction: unit.judged(), ..*unit };
    let other = ManaGroup { mana: spent_as, ..itself };
    owed_symbols(owed).any(|(symbol, _)| !symbol.snow() && pays(&other, symbol, &Spending::PLAIN) && !pays(&itself, symbol, &Spending::PLAIN))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::static_rules::{AnyColorFrom, as_any_color};

    fn unit(mana: Mana) -> ManaGroup {
        ManaGroup { mana, snow: false, restriction: None, from: None, n: 1 }
    }

    /// CR 107.4, 106.6, 107.4h, 609.4b: a unit pays a symbol of its type, a hybrid symbol with a half of it, X's part where its
    /// type may pay that, generic mana, and {S} only from a snow source; restricted mana only what its restriction allows; and a
    /// type it may be spent as though it were, or any color or type where the whole cost may be paid so - never {C} as though
    /// of any color.
    #[test]
    fn a_unit_pays_a_symbol_as_its_type_its_restriction_and_the_permissions_say() {
        let plain = Spending::PLAIN;
        assert!(pays(&unit(Mana::W), Symbol::Type(Mana::W), &plain));
        assert!(!pays(&unit(Mana::W), Symbol::Type(Mana::R), &plain));
        assert!(pays(&unit(Mana::W), Symbol::Hybrid(Mana::W, Mana::U), &plain));
        assert!(pays(&unit(Mana::C), Symbol::Generic, &plain));
        assert!(pays(&unit(Mana::B), Symbol::X(XMana::only(Mana::B)), &plain));
        assert!(!pays(&unit(Mana::R), Symbol::X(XMana::only(Mana::B)), &plain));
        assert!(!pays(&unit(Mana::G), Symbol::Snow, &plain));
        assert!(pays(&ManaGroup { snow: true, ..unit(Mana::G) }, Symbol::Snow, &plain));
        let creatures = ManaGroup { restriction: Some(ManaRestriction::CREATURE_SPELLS), ..unit(Mana::G) };
        assert!(!pays(&creatures, Symbol::Generic, &plain));
        assert!(!pays(&creatures, Symbol::Generic, &Spending::of(Some(ManaPayment::Other { symbols: CostSymbols::NONE }))));
        let mut white_as_red = AS_ITSELF;
        white_as_red[Mana::W as usize] = 1 << Mana::R as u8;
        let sunglasses = Spending::as_though(white_as_red);
        assert!(pays(&unit(Mana::W), Symbol::Type(Mana::R), &sunglasses));
        assert!(!pays(&unit(Mana::U), Symbol::Type(Mana::R), &sunglasses));
        assert!(!pays(&unit(Mana::W), Symbol::Type(Mana::R), &sunglasses.as_itself()));
        let lattice = Spending::new(None, AnyMana::Color, AS_ITSELF);
        assert!(pays(&unit(Mana::C), Symbol::Type(Mana::U), &lattice));
        assert!(!pays(&unit(Mana::R), Symbol::Type(Mana::C), &lattice));
        assert!(pays(&unit(Mana::R), Symbol::Type(Mana::C), &Spending::new(None, AnyMana::Type, AS_ITSELF)));
    }

    /// CR 106.6, 107.4b, 107.4h, 609.4b: mana that can't be spent to pay generic mana costs pays a colored symbol, {C} and a hybrid one as
    /// other mana does, and one it may be spent on as though it were of its color; never generic mana, X nor {S}, a generic symbol too, whatever the
    /// permissions, on any payment. With "only to cast spells" beside it, only a spell's.
    #[test]
    fn mana_that_cant_pay_generic_costs_pays_symbols_alone() {
        let green = ManaGroup { restriction: Some(ManaRestriction::NotGeneric), ..unit(Mana::G) };
        let payment = Some(ManaPayment::OTHER);
        for how in [Spending::PLAIN, Spending::of(payment)] {
            assert!(pays(&green, Symbol::Type(Mana::G), &how) && pays(&green, Symbol::Hybrid(Mana::G, Mana::U), &how));
            assert!(pays(&ManaGroup { mana: Mana::C, ..green }, Symbol::Type(Mana::C), &how));
            assert!(!pays(&ManaGroup { snow: true, ..green }, Symbol::Snow, &how) && pays(&ManaGroup { snow: true, ..unit(Mana::G) }, Symbol::Snow, &how));
            assert!(!pays(&green, Symbol::Generic, &how) && !pays(&green, Symbol::X(XMana::only(Mana::G)), &how) && !pays(&green, Symbol::Type(Mana::R), &how));
        }
        let lattice = Spending::new(payment, AnyMana::Color, AS_ITSELF);
        assert!(pays(&green, Symbol::Type(Mana::R), &lattice) && !pays(&green, Symbol::Generic, &lattice));
        // {1}{R}{G} viewed as mana of any color pays it: three generic, two of them symbols.
        let view = AnyMana::Color.view(&mana("{1}{R}{G}"));
        assert_eq!((view.generic, view.any_symbols()), (3, 2));
        assert!(pays_owed(&green, &view, &lattice.viewed()) && !pays_owed(&green, &AnyMana::Type.view(&mana("{3}")), &lattice.viewed()));
        let x = ManaCost::ZERO.plus_x(2, XMana::only(Mana::R));
        assert!(!pays_only_as(&green, &x, Mana::R) && pays_only_as(&green, &mana("{R}"), Mana::R));
        assert!(!pays(&ManaGroup { restriction: Some(ManaRestriction::OnlySpellsNotGeneric), ..green }, Symbol::Type(Mana::G), &Spending::of(payment)));
    }

    #[test]
    fn a_unit_spent_as_though_it_were_another_type_is_offered_only_where_that_pays_more() {
        // CR 609.4b: white as though red is offered for an {R}, a red hybrid without white, and X's part only red may pay;
        // not for generic mana (white pays that as itself) nor for {R/W} (white pays it as its own half).
        let white = unit(Mana::W);
        assert!(pays_only_as(&white, &mana("{R}"), Mana::R));
        assert!(pays_only_as(&white, &mana("{R/G}"), Mana::R));
        assert!(!pays_only_as(&white, &mana("{2}"), Mana::R));
        assert!(!pays_only_as(&white, &mana("{R/W}"), Mana::R));
        let x = ManaCost::ZERO.plus_x(2, XMana::only(Mana::R));
        assert!(pays_only_as(&white, &x, Mana::R));
        assert!(!pays_only_as(&white, &ManaCost::ZERO.plus_x(2, XMana::either(Mana::W, Mana::R)), Mana::R));
        // A unit's widening reaches every type each of its types may be spent as (`Spending::types`), and only those.
        let mut white_as_red = AS_ITSELF;
        white_as_red[Mana::W as usize] = 1 << Mana::R as u8;
        let how = Spending::as_though(white_as_red);
        assert_eq!(how.types(1 << Mana::W as u8, false), 1 << Mana::W as u8 | 1 << Mana::R as u8);
        assert_eq!(how.types(1 << Mana::U as u8, false), 1 << Mana::U as u8);
    }

    #[test]
    fn mana_from_a_snow_source_may_be_spent_as_though_it_were_any_color_and_other_mana_may_not() {
        // CR 609.4b, 107.4h: "mana from snow sources as though it were mana of any color" (Draugr Necromancer) - colorless mana too,
        // which still pays no other type's {C}: a color is no colorless mana (CR 105.1, 106.1b).
        let snowy = Spending::as_though(as_any_color(AS_ITSELF, AnyColorFrom::SNOW));
        assert!(snowy.reads_snow() && snowy.by_flow() && !Spending::PLAIN.reads_snow());
        for mana in [Mana::U, Mana::C] {
            let from_snow = ManaGroup { snow: true, ..unit(mana) };
            assert!(pays(&from_snow, Symbol::Type(Mana::R), &snowy) && !pays(&unit(mana), Symbol::Type(Mana::R), &snowy), "{mana:?}");
            assert_eq!(snowy.as_others(&from_snow), 0b0001_1111 & !(1 << mana as u8), "every color but its own");
            assert_eq!(snowy.as_others(&unit(mana)), 0);
        }
        assert!(!pays(&ManaGroup { snow: true, ..unit(Mana::U) }, Symbol::Type(Mana::C), &snowy));
        assert!(!pays(&ManaGroup { snow: true, ..unit(Mana::U) }, Symbol::Type(Mana::R), &snowy.as_itself()));
    }
}
