#!/usr/bin/env python3
"""
Performance test script for the GUI with large remote lists or deep directory trees.
"""

import sys
import os
import time
import json

# Add the parent directory to the path so we can import from gui
sys.path.insert(0, os.path.join(os.path.dirname(__file__), ".."))

from gui.main import get_rclone_remotes, get_remote_directory_tree
from gui.remote_validation import validate_remote_name, sanitize_remote_path

def create_large_remote_list(size=1000):
    """Create a large list of mock remotes for testing."""
    remotes = {}
    for i in range(size):
        name = f"remote_{i}"
        remotes[name] = {"type": "drive" if i % 3 == 0 else "s3" if i % 3 == 1 else "local"}
    return remotes

def create_deep_directory_tree(depth=10, branches=5):
    """Create a deep directory tree structure for testing."""
    tree = []
    
    def add_level(current_path, current_depth):
        if current_depth >= depth:
            return
        
        for i in range(branches):
            path = f"{current_path}/dir_{i}" if current_path else f"dir_{i}"
            tree.append({
                "Name": f"dir_{i}",
                "Path": path,
                "Size": 0,
                "MimeType": "inode/directory",
                "ModTime": "2025-01-01T00:00:00Z",
                "IsDir": True
            })
            add_level(path, current_depth + 1)
    
    add_level("", 0)
    return tree

def test_large_remote_list_performance():
    """Test performance with a large list of remotes."""
    print("Testing performance with large remote list...")
    
    # Create a large list of mock remotes
    large_remotes = create_large_remote_list(1000)
    print(f"Created {len(large_remotes)} mock remotes")
    
    # Test validation performance
    start_time = time.time()
    validated_count = 0
    for name in large_remotes.keys():
        if validate_remote_name(name):
            validated_count += 1
    end_time = time.time()
    
    print(f"Validated {validated_count} remote names in {end_time - start_time:.4f} seconds")
    print(f"Average validation time: {(end_time - start_time) / len(large_remotes) * 1000:.4f} ms per remote")

def test_deep_directory_tree_performance():
    """Test performance with a deep directory tree."""
    print("\nTesting performance with deep directory tree...")
    
    # Create a deep directory tree
    deep_tree = create_deep_directory_tree(8, 4)
    print(f"Created directory tree with {len(deep_tree)} items")
    
    # In a real test, we would test the GUI's ability to display this tree
    # For now, we'll just verify the data structure is correct
    start_time = time.time()
    
    # Simulate processing the tree (similar to what the GUI does)
    processed_items = []
    for item in deep_tree:
        processed_items.append({
            "name": item["Name"],
            "path": item["Path"],
            "is_dir": item["IsDir"]
        })
    
    end_time = time.time()
    print(f"Processed {len(processed_items)} items in {end_time - start_time:.4f} seconds")
    print(f"Average processing time: {(end_time - start_time) / len(deep_tree) * 1000:.4f} ms per item")

def test_remote_path_sanitization_performance():
    """Test performance of remote path sanitization."""
    print("\nTesting remote path sanitization performance...")
    
    # Create test data
    remote_names = [f"remote_{i}" for i in range(1000)]
    paths = [f"path/to/directory_{i}" for i in range(1000)]
    
    start_time = time.time()
    for i in range(len(remote_names)):
        sanitized = sanitize_remote_path(remote_names[i], paths[i])
    end_time = time.time()
    
    print(f"Sanitized {len(remote_names)} remote paths in {end_time - start_time:.4f} seconds")
    print(f"Average sanitization time: {(end_time - start_time) / len(remote_names) * 1000:.4f} ms per path")

def main():
    """Run all performance tests."""
    print("Starting GUI performance tests...")
    
    test_large_remote_list_performance()
    test_deep_directory_tree_performance()
    test_remote_path_sanitization_performance()
    
    print("\nAll performance tests completed!")

if __name__ == "__main__":
    main()
