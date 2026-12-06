// Copyright (c) 2009-2010 Satoshi Nakamoto
// Copyright (c) 2009-2015 The Bitcoin Core developers
// Distributed under the MIT software license, see the accompanying
// file COPYING or http://www.opensource.org/licenses/mit-license.php.

#include <hash.h>
#include <primitives/block.h>
#include <primitives/powcache.h>
#include <sync.h>
#include <uint256.h>
#include <util.h>
#include <utilstrencodings.h>

#include <cstdlib>
#include <kunoda_rust.h>

uint256 CBlockHeader::GetHash() const
{
    return SerializeHash(*this);
}

uint256 CBlockHeader::ComputeHash() const
{
    // GhostRider dihitung sepenuhnya oleh pustaka Rust (folder rust/). Jalur C++ (HashGR) sudah dilepas.
    uint256 r;
    const size_t hdrLen = (size_t)(END(nNonce) - BEGIN(nVersion));
    const int rc = kunoda_hash_c((const uint8_t*)BEGIN(nVersion), hdrLen, hashPrevBlock.begin(), r.begin());
    if (rc != 0) {
        // Hanya terjadi untuk argumen tidak valid. Lebih baik berhenti daripada mengembalikan hash salah.
        LogPrintf("FATAL: kunoda_hash_c gagal rc=%d\n", rc);
        std::abort();
    }
    return r;
}

uint256 CBlockHeader::GetPOWHash(bool readCache) const
{
    LOCK(cs_pow);
    CPowCache& cache(CPowCache::Instance());

    uint256 headerHash = GetHash();
    uint256 powHash;
    bool found = false;

    if (readCache) {
        found = cache.get(headerHash, powHash);
    }

    if (!found || cache.IsValidate()) {
        uint256 powHash2 = ComputeHash();
        if (found && powHash2 != powHash) {
           LogPrintf("PowCache failure: headerHash: %s, from cache: %s, computed: %s, correcting\n", headerHash.ToString(), powHash.ToString(), powHash2.ToString());
        }
        powHash = powHash2;
        cache.erase(headerHash); // If it exists, replace it
        cache.insert(headerHash, powHash2);
    }
    return powHash;
}

std::string CBlock::ToString() const
{
    std::stringstream s;
    s << strprintf("CBlock(hash=%s, ver=0x%08x, hashPrevBlock=%s, hashMerkleRoot=%s, nTime=%u, nBits=%08x, nNonce=%u, vtx=%u)\n",
        GetHash().ToString(),
        nVersion,
        hashPrevBlock.ToString(),
        hashMerkleRoot.ToString(),
        nTime, nBits, nNonce,
        vtx.size());
    for (const auto& tx : vtx) {
        s << "  " << tx->ToString() << "\n";
    }
    return s.str();
}
