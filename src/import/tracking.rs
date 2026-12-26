#[derive(Debug)]
pub(super) enum DmaImage<P, T> {
    UnImported(P),
    Imported(T, Ownership),
    Applied(T, Ownership),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Ownership {
    Foreign,
    Acquired,
}

impl<P, T> DmaImage<P, T> {
    pub(super) fn prepare<G>(
        self,
        target: Option<&mut G>,
        import: impl FnOnce(P) -> Option<T>,
        apply: impl FnOnce(&mut G, &T),
    ) -> Option<Self> {
        let Some(target) = target else {
            return match self {
                Self::Applied(..) => None,
                pending => Some(pending),
            };
        };
        let (tex, owner) = match self {
            Self::UnImported(pending) => (import(pending)?, Ownership::Foreign),
            Self::Imported(tex, owner) | Self::Applied(tex, owner) => (tex, owner),
        };
        apply(target, &tex);
        Some(Self::Applied(tex, owner))
    }
}

pub(super) enum ImageQueueTransfer {
    Acquire,
    Release,
}

pub(super) struct RecordedTransfers<'a> {
    owners: Vec<&'a mut Ownership>,
    destination: Ownership,
}

impl RecordedTransfers<'_> {
    pub(super) fn complete(self) {
        for owner in self.owners {
            *owner = self.destination;
        }
    }
}

impl ImageQueueTransfer {
    pub(super) fn record<'a, P: 'a, T: 'a>(
        &self,
        images: impl Iterator<Item = &'a mut DmaImage<P, T>>,
        mut record: impl FnMut(&T) -> bool,
    ) -> RecordedTransfers<'a> {
        let (source, destination) = match self {
            Self::Acquire => (Ownership::Foreign, Ownership::Acquired),
            Self::Release => (Ownership::Acquired, Ownership::Foreign),
        };
        let mut owners = Vec::new();
        for image in images {
            let (tex, owner) = match image {
                DmaImage::UnImported(_) => continue,
                DmaImage::Imported(tex, owner) | DmaImage::Applied(tex, owner) => (tex, owner),
            };
            if *owner == source && record(tex) {
                owners.push(owner);
            }
        }
        RecordedTransfers { owners, destination }
    }
}
